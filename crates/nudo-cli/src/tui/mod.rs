//! Terminal UI: `nudo` with no arguments in a terminal, or `nudo tui`.

mod app;
mod dates;
mod follow;
mod icons;
mod job;
mod keymap;
mod live;
mod markdown;
mod pill;
mod select;
mod state;
mod text;
mod theme;
mod ui;
mod undo;
mod worker;

use std::net::Ipv4Addr;
use std::panic::PanicHookInfo;
use std::path::PathBuf;
use std::process::Command as Process;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use chrono::Local;
use crossterm::clipboard::CopyToClipboard;
use nudo_core::project::ProjectIdentity;
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::MoveTo;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyEventKind, KeyboardEnhancementFlags, MouseButton, MouseEventKind,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode, supports_keyboard_enhancement,
};
use ratatui::layout::Rect;
use uuid::Uuid;

use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use app::{App, Live, LoadState, Mode, View};
#[cfg(test)]
use job::Load;
use live::LiveEvent;
pub use worker::FindHome;
use worker::{InputQueue, Worker};

/// Pause between reloads triggered by live events, so bursts reload once.
const RELOAD_DEBOUNCE: Duration = Duration::from_millis(300);
/// Longest stretch of key handling between two frames.
const FRAME_BUDGET: Duration = Duration::from_millis(50);
/// Longest wait for keys while work is on its way, so that it shows when it arrives.
/// Keys are not read on a thread of their own, which would take them from `$EDITOR`.
const BUSY_POLL: Duration = Duration::from_millis(30);

/// `follow`: a file where another program writes the directory the user is at; see
/// [`follow`].
pub fn run(
    client: &Client,
    config: &Config,
    find_home: FindHome,
    all: bool,
    follow: Option<PathBuf>,
) -> Result<()> {
    let mut app = App::new(
        None,
        Local::now().date_naive(),
        server_label(config.server()),
    );
    if all {
        app.view = View::All;
    }
    app.load_state = LoadState::Loading;
    app.theme = theme::Theme::detect();
    app.icons = config.tui_icons();
    app.server_is_local = crate::autostart::is_local(config.server());
    app.sidebar = state::load().sidebar;

    // Before `try_init`, which chains its own restoring hook onto this one.
    let original = forward_panic_hook();
    let mut terminal = ratatui::try_init()
        .map_err(|e| Error::Terminal(fl!("tui-error-terminal", error = e.to_string())))?;
    let _paste = BracketedPaste::enable();
    let keyboard = KeyboardEnhancement::enable();
    restore_only_on_main(original, std::thread::current().id());
    let mut worker = Worker::spawn(client.clone());
    worker.start(find_home);
    let followed = follow.map(follow::spawn);
    let result = event_loop(&mut terminal, &mut app, config, &mut worker, followed);
    // Still on the alternate screen, where the flags were pushed: the stack of the main
    // screen is another one.
    drop(keyboard);
    ratatui::restore();
    result
}

type PanicHook = Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync>;

/// Takes the current panic hook and installs one that only forwards to it, so that the
/// hooks chained afterwards can be told apart from it.
fn forward_panic_hook() -> PanicHook {
    let original: PanicHook = Arc::from(std::panic::take_hook());
    let forward = original.clone();
    std::panic::set_hook(Box::new(move |info| forward(info)));
    original
}

/// Whether the current thread is the one the TUI runs on.
fn on_main(main: ThreadId) -> bool {
    std::thread::current().id() == main
}

/// A panic on a background thread (the worker, the live stream) is reported through its
/// channel while the TUI keeps running, so only the main thread's panic restores the
/// terminal and pops the keyboard flags; the other threads just print their message.
fn restore_only_on_main(original: PanicHook, main: ThreadId) {
    // The hooks chained since `forward_panic_hook`: ratatui's restore, then the original.
    let restoring = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if on_main(main) {
            // The panic message and the terminal restore come after this.
            pop_keyboard();
            restoring(info);
        } else {
            original(info);
        }
    }));
}

/// Whether the keyboard enhancement flags are pushed on the terminal right now.
static KEYBOARD_PUSHED: AtomicBool = AtomicBool::new(false);

/// Asks the terminal to tell `shift+enter` from `enter` (the kitty keyboard protocol),
/// when it speaks it; the other keys for a new line work either way. Popped again when
/// dropped, on a panic (see `restore_only_on_main`) and around the editor, so that no exit leaves the shell
/// receiving escape sequences for its keys.
struct KeyboardEnhancement;

impl KeyboardEnhancement {
    fn enable() -> Self {
        if supports_keyboard_enhancement().unwrap_or(false) {
            push_keyboard();
        }
        KeyboardEnhancement
    }
}

impl Drop for KeyboardEnhancement {
    fn drop(&mut self) {
        pop_keyboard();
    }
}

fn push_keyboard() {
    if !KEYBOARD_PUSHED.swap(true, Ordering::SeqCst)
        && execute!(
            std::io::stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )
        .is_err()
    {
        KEYBOARD_PUSHED.store(false, Ordering::SeqCst);
    }
}

/// Does nothing unless the flags are pushed, so that it never pops what is not ours.
fn pop_keyboard() {
    if KEYBOARD_PUSHED.swap(false, Ordering::SeqCst) {
        let _ = execute!(std::io::stdout(), PopKeyboardEnhancementFlags);
    }
}

/// Pasted text as one event, so that its line breaks do not act as Enter and what
/// follows them as keys. Off again when dropped, like the mouse below.
struct BracketedPaste;

impl BracketedPaste {
    fn enable() -> Self {
        let _ = execute!(std::io::stdout(), EnableBracketedPaste);
        BracketedPaste
    }
}

impl Drop for BracketedPaste {
    fn drop(&mut self) {
        let _ = execute!(std::io::stdout(), DisableBracketedPaste);
    }
}

/// Mouse reporting, off again when dropped so that no exit leaves it on in the shell.
#[derive(Default)]
struct MouseCapture {
    on: bool,
}

impl MouseCapture {
    fn set(&mut self, on: bool) {
        if on != self.on {
            self.on = on;
            let _ = if on {
                execute!(std::io::stdout(), EnableMouseCapture)
            } else {
                execute!(std::io::stdout(), DisableMouseCapture)
            };
        }
    }
}

impl Drop for MouseCapture {
    fn drop(&mut self) {
        self.set(false);
    }
}

#[expect(
    clippy::cognitive_complexity,
    reason = "every timer, wake-up and event source is decided inline in the loop; pure decision functions in #405"
)]
#[expect(
    clippy::too_many_lines,
    reason = "polls input, live events and the worker in one body; input goes through Msg and update handlers in #415"
)]
fn event_loop(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    config: &Config,
    worker: &mut Worker,
    followed: Option<Receiver<ProjectIdentity>>,
) -> Result<()> {
    // Sooner than the first wait for keys.
    worker.poll(app);
    // Followed once the first request has had its chance to start a local server, or the
    // stream would find nobody there and wait for its next retry.
    let mut events = None;
    let mut dirty = false;
    let mut last_reload = Instant::now();
    // Drawing builds every row, so it only happens when something changed.
    let mut redraw = true;
    // Saved as soon as it changes, so it survives the UI being killed.
    let mut sidebar = app.sidebar;
    let mut mouse = MouseCapture::default();
    let mut queue = InputQueue::default();
    while !app.quit {
        if app.sidebar != sidebar {
            sidebar = app.sidebar;
            state::save(&state::State { sidebar });
        }
        let width = terminal
            .size()
            .map_err(|e| Error::Terminal(e.to_string()))?
            .width;
        app.sidebar_fits = width >= ui::SIDEBAR_MIN_WIDTH;
        app.set_work(worker.pending(), worker.saving(), Instant::now());
        let day = app.today;
        redraw |= app.tick(
            Instant::now(),
            Local::now().date_naive(),
            // Its column, or the whole width while it has the focus.
            match app.sidebar_fits {
                true => app.sidebar,
                false => app.focus == app::Focus::Sidebar,
            },
        );
        if app.today != day {
            // The overdue counts of the sidebar come from the server for the new day.
            worker.reload();
            last_reload = Instant::now();
            redraw = true;
        }
        // Captured, clicks reach the panels and the wheel arrives as mouse events, which
        // scroll the panel under the pointer. Inputs, popups and the screens before the
        // data leave it off: there the terminal turns the wheel into arrow keys, and text
        // can be selected without the terminal's bypass modifier.
        mouse.set(app.mode == Mode::Normal && app.load_state == LoadState::Ready);
        if redraw {
            redraw = false;
            terminal
                .draw(|frame| ui::draw(frame, app))
                .map_err(|e| Error::Terminal(e.to_string()))?;
        }

        // Every pending event before the next frame: a mouse wheel with inertia sends
        // arrow keys faster than a frame per key could keep up with.
        // Batches still end every 50 ms, so the list keeps moving while the keys come.
        let mut wait = if app.animating() {
            ui::LOGO_STEP
        } else {
            Duration::from_millis(200)
        };
        // Wake up for the moment a highlight fades.
        if let Some(expiry) = app.next_expiry(Instant::now()) {
            wait = wait.min(expiry);
        }
        if worker.pending() {
            wait = wait.min(BUSY_POLL);
        }
        // Wake up for the moment typing has stopped for long enough to search.
        if let Some(search) = worker.search_wait(app, Instant::now()) {
            wait = wait.min(search);
        }
        // And for the moment `J`/`K` have stopped for long enough to save the new order.
        if let Some(reorder) = worker.reorder_wait(app, Instant::now()) {
            wait = wait.min(reorder);
        }
        let mut batch = None;
        while !app.quit
            && batch.is_none_or(|start: Instant| start.elapsed() < FRAME_BUDGET)
            && event::poll(wait).map_err(|e| Error::Terminal(e.to_string()))?
        {
            wait = Duration::ZERO;
            batch.get_or_insert_with(Instant::now);
            let event = event::read().map_err(|e| Error::Terminal(e.to_string()))?;
            // Pointer moves come by the hundred and mean nothing: no redraw for them. Any
            // other event, a resize included, may change the screen. Dragging selects
            // text in the detail.
            let clicks = matches!(
                &event,
                Event::Mouse(mouse) if matches!(
                    mouse.kind,
                    MouseEventKind::Down(MouseButton::Left)
                        | MouseEventKind::Drag(MouseButton::Left)
                        | MouseEventKind::Up(MouseButton::Left)
                        | MouseEventKind::ScrollUp
                        | MouseEventKind::ScrollDown
                )
            );
            if matches!(event, Event::Mouse(_)) && !clicks {
                continue;
            }
            redraw = true;
            match &event {
                Event::Paste(_) | Event::Mouse(_) => queue.push(event, worker, app),
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    queue.push(event, worker, app);
                }
                _ => continue,
            }
            let drained = queue.drain(worker, app, |app, id| edit_notes(terminal, app, id));
            if drained.commands {
                last_reload = Instant::now();
            }
        }

        if events.is_none() && worker.server_had_its_chance() {
            events = Some(live::spawn(
                config.server().to_string(),
                config.token().map(String::from),
            ));
        }
        while let Some(event) = events.as_ref().and_then(|events| events.try_recv().ok()) {
            redraw = true;
            match event {
                LiveEvent::Connected => {
                    app.live = Live::Connected;
                    // On every connection: it may be a new server after a deploy.
                    worker.health();
                }
                LiveEvent::Disconnected(why) => {
                    app.live = Live::Offline(why);
                    app.server_version = None;
                }
                LiveEvent::Changed => dirty = true,
                LiveEvent::Task(change) => {
                    // The reload on its way shows this session's own write already.
                    if !worker.reload_includes(app, change.id) {
                        app.queue_change(change);
                        dirty = true;
                    }
                }
            }
        }
        if dirty && last_reload.elapsed() >= RELOAD_DEBOUNCE {
            dirty = false;
            last_reload = Instant::now();
            worker.reload();
        }
        redraw |= worker.poll(app);
        while let Some(identity) = followed.as_ref().and_then(|f| f.try_recv().ok()) {
            app.follow(identity);
        }
        let (changed, reload) = app.open_followed();
        redraw |= changed;
        if reload.is_some() {
            worker.reload();
        }
        if worker.take_failed() {
            queue.write_failed(app);
        }
        let drained = queue.drain(worker, app, |app, id| edit_notes(terminal, app, id));
        redraw |= drained.events;
        if drained.commands {
            last_reload = Instant::now();
        }
        if let Some(text) = app.take_clipboard() {
            // OSC 52: the terminal puts it on the system clipboard, over ssh too. One
            // that does not speak it ignores it.
            let _ = execute!(std::io::stdout(), CopyToClipboard::to_clipboard_from(text));
        }
    }
    // Keys wait for the writes before them, so none is on its way by now.
    match queue.parting_failure(app) {
        Some(failure) => Err(Error::Terminal(failure)),
        None => Ok(()),
    }
}

/// Loads projects and tasks right here, as the worker does; see [`Load`].
#[cfg(test)]
pub(super) fn load(client: &Client, app: &mut App) -> Result<()> {
    Load::of(app).run(client)?.apply(app);
    Ok(())
}

/// Carries out a command right here, as the worker does; failures end up in the footer.
#[cfg(test)]
fn apply(
    client: &Client,
    app: &mut App,
    command: app::Command,
    edit_notes: impl FnOnce(&App, Uuid) -> Result<Option<String>>,
) {
    let pending = job::begin(app, &command);
    let mut writes = true;
    let outcome = job::prepare(app, command, edit_notes).and_then(|job| {
        writes = job.writes();
        job.run(client)
    });
    if let Some(after) = job::finish(app, pending, outcome, writes) {
        match load(client, app) {
            Ok(()) => after.apply(app),
            Err(e) => app.set_status(e.localized(), true),
        }
    }
}

/// Opens the notes in `$VISUAL`/`$EDITOR` (default `vi`) with the TUI suspended. Returns
/// them if they changed.
fn edit_notes(terminal: &mut DefaultTerminal, app: &App, id: Uuid) -> Result<Option<String>> {
    let task = app
        .task(id)
        .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?;
    let path = std::env::temp_dir().join(format!("nudo-{}.md", task.short_id()));
    std::fs::write(&path, &task.notes_md).map_err(|e| Error::Io(e.to_string()))?;

    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".into());
    let mut words = editor.split_whitespace();
    let program = words.next().unwrap_or("vi");

    // Popped while still on the alternate screen, and pushed again once back on it.
    let enhanced = KEYBOARD_PUSHED.load(Ordering::SeqCst);
    pop_keyboard();
    let _ = disable_raw_mode();
    let _ = execute!(
        std::io::stdout(),
        DisableBracketedPaste,
        LeaveAlternateScreen,
        Clear(ClearType::All),
        MoveTo(0, 0)
    );
    // A terminal editor covers this; a graphical one (e.g. `code --wait`) leaves the
    // terminal waiting, so say why and how to get back. This goes to the plain terminal,
    // not through ratatui, so the title's control characters are escaped here.
    println!(
        "{}",
        fl!(
            "tui-editing-notes",
            title = nudo_core::text::escape_line(&task.title).into_owned(),
            editor = editor.as_str()
        )
    );
    let status = Process::new(program).args(words).arg(&path).status();
    let _ = enable_raw_mode();
    let _ = execute!(
        std::io::stdout(),
        EnterAlternateScreen,
        EnableBracketedPaste
    );
    if enhanced {
        push_keyboard();
    }
    // Make the next frame redraw everything. `resize` clears the screen without asking
    // the terminal for the cursor position, which `clear` does and some terminals do not
    // answer. Best effort: a failed redraw must not lose the notes.
    if let Ok(size) = terminal.size() {
        let _ = terminal.resize(Rect::new(0, 0, size.width, size.height));
    }

    let notes = std::fs::read_to_string(&path).map_err(|e| Error::Io(e.to_string()));
    let _ = std::fs::remove_file(&path);
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-exited",
                program = program,
                status = s.to_string()
            )));
        }
        Err(e) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-run",
                program = program,
                error = e.to_string()
            )));
        }
    }
    let notes = notes?;
    Ok((notes != task.notes_md).then_some(notes))
}

/// Short name for the header: `host:7878`, or `local`. IPv4 and bracketed
/// IPv6 hosts are shown whole; only DNS names are cut to their first label.
fn server_label(server: &str) -> String {
    let rest = server.split_once("://").map_or(server, |(_, r)| r);
    let authority = rest.split('/').next().unwrap_or(rest);
    let authority = authority.rsplit_once('@').map_or(authority, |(_, a)| a);
    let (host, port) = if authority.starts_with('[') {
        match authority.split_once(']') {
            Some((h, p)) => (&authority[..=h.len()], p.strip_prefix(':')),
            None => (authority, None),
        }
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (authority, None),
        }
    };
    let port = port.filter(|p| !p.is_empty());
    if matches!(host, "127.0.0.1" | "localhost" | "[::1]") {
        return fl!("tui-server-local");
    }
    let short = if host.starts_with('[') || host.parse::<Ipv4Addr>().is_ok() {
        host
    } else {
        host.split('.').next().unwrap_or(host)
    };
    match port {
        Some(p) => format!("{short}:{p}"),
        None => short.to_string(),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod panic_hook_tests {
    use super::on_main;

    #[test]
    fn only_the_main_thread_restores_the_terminal() {
        let main = std::thread::current().id();
        assert!(on_main(main));
        assert!(!std::thread::spawn(move || on_main(main)).join().unwrap());
    }
}

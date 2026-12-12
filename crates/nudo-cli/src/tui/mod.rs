//! Terminal UI: `nudo` with no arguments in a terminal, or `nudo tui`.

mod app;
mod components;
mod runtime;
mod shared;
mod update;
mod view;

use std::backtrace::{Backtrace, BacktraceStatus};
use std::io::Write;
use std::net::Ipv4Addr;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

use chrono::{Local, NaiveDate};
use crossterm::clipboard::CopyToClipboard;
use nudo_core::model::Task;
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::MoveTo;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, Event, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode, supports_keyboard_enhancement,
};
use ratatui::layout::Rect;

use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use app::frame_map::FrameMap;
use app::{App, LoadState, View};
#[cfg(test)]
use runtime::effect::Load;
use runtime::event_loop::{Io, Terminal, event_loop};
use runtime::msg::Background;
pub use runtime::worker::FindHome;
use runtime::worker::Worker;
use runtime::{follow, live, opener, settings, state};
#[cfg(test)]
use shared::effect::Effect;
use shared::effect::InEditor;
use shared::links::OpenUrl;
use shared::theme::{TerminalAnswer, Theme};

/// `follow`: a file where another program writes the directory the user is at; see
/// [`follow`].
pub fn run(
    client: &Client,
    config: &Config,
    find_home: FindHome,
    all: bool,
    follow: Option<PathBuf>,
) -> Result<()> {
    let loaded = load_theme(config)?;
    let mut app = App::new(
        None,
        Local::now().date_naive(),
        server_label(config.server()),
    );
    if all {
        app.open_view(View::All);
    }
    app.set_load_state(LoadState::Loading);
    let ground = config.tui_background()?;
    let (detected, answer) = Theme::detect_terminal();
    app.set_theme(Theme::for_terminal(detected, &loaded, ground));
    settings::apply_flags(&mut app, config);
    let density = config.tui_density()?;
    app.set_density(density);
    app.set_lang(config.lang());
    let snapshot = settings::snapshot(config);
    app.set_settings(snapshot.clone());
    app.set_author(crate::author::resolve(None, config.author()));
    app.set_server_is_local(crate::autostart::is_local(config.server()));
    app.set_over_ssh(opener::over_ssh(|var| std::env::var_os(var)));
    let remembered = state::load();
    app.set_sidebar(remembered.sidebar);
    app.set_ids(remembered.ids);
    app.set_folded(remembered.folded);
    app.set_factory(remembered.factory);

    // Before `try_init`, which chains its own restoring hook onto this one.
    let original = forward_panic_hook();
    let noted = Arc::new(BackgroundPanic::default());
    let mut terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(e) => {
            put_back(original);
            return Err(Error::Terminal(fl!(
                "tui-error-terminal",
                error = e.to_string()
            )));
        }
    };
    let _paste = BracketedPaste::enable();
    let _focus = FocusReports::enable();
    let keyboard = KeyboardEnhancement::enable();
    restore_only_on_main(std::thread::current().id(), noted.clone());
    let background = Background::channel();
    let mut worker = Worker::spawn(client.clone(), background.sender());
    worker.start(find_home);
    if let Some(file) = follow {
        follow::spawn(file, background.sender());
    }
    settings::spawn_for_config(
        settings::Settings::at_startup(config, density, ground, loaded.clone(), snapshot.clone()),
        background.sender(),
    );
    let start_live = |tx| {
        live::spawn(
            config.server().to_string(),
            config.token().map(String::from),
            client.session_id(),
            tx,
        );
    };
    let result = {
        // Mouse capture goes off as it is dropped, before the keyboard flags and the screen.
        let mut tty = Tty {
            terminal: &mut terminal,
            mouse: MouseCapture::default(),
            answers: !matches!(answer, TerminalAnswer::Silent),
            over_ssh: runtime::opener::over_ssh(|name| std::env::var_os(name)),
            apple_terminal: !view::hyperlink::knows_underline_styles(|name| std::env::var_os(name)),
        };
        event_loop(
            &mut tty,
            &mut app,
            &mut worker,
            background,
            start_live,
            loaded,
            Terminal { detected, ground },
        )
    };
    // Still on the alternate screen, where the flags were pushed: the stack of the main
    // screen is another one.
    drop(keyboard);
    ratatui::restore();
    if let Some(message) = noted.take() {
        // The main screen again: nothing is painted over the list.
        let _ = writeln!(
            std::io::stderr().lock(),
            "{}",
            fl!("tui-background-panic", message = message)
        );
    }
    put_back(original);
    result
}

type PanicHook = Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync>;

/// Takes the current panic hook and installs one that only forwards to it, so that the
/// hooks chained afterwards can be told apart from it. Returns the original, for
/// [`put_back`].
fn forward_panic_hook() -> PanicHook {
    let original: PanicHook = Arc::from(std::panic::take_hook());
    let forwarded = original.clone();
    std::panic::set_hook(Box::new(move |info| forwarded(info)));
    original
}

/// Leaves the original panic hook in place of the ones `run` chained, so that a panic after
/// the TUI is gone is reported as it would be without it.
fn put_back(original: PanicHook) {
    std::panic::set_hook(Box::new(move |info| original(info)));
}

/// Whether the current thread is the one the TUI runs on.
fn on_main(main: ThreadId) -> bool {
    std::thread::current().id() == main
}

/// The first panic of a background thread, kept to be printed once the terminal is restored:
/// the default hook would write it over the alternate screen, in raw mode.
#[derive(Default)]
struct BackgroundPanic(Mutex<Option<String>>);

impl BackgroundPanic {
    /// Keeps the first panic only. Never panics: if the lock is poisoned it does nothing.
    fn note(&self, info: &PanicHookInfo<'_>) {
        let Ok(mut slot) = self.0.lock() else { return };
        if slot.is_none() {
            let backtrace = Backtrace::capture();
            *slot = Some(if backtrace.status() == BacktraceStatus::Captured {
                format!("{info}\n{backtrace}")
            } else {
                info.to_string()
            });
        }
    }

    fn take(&self) -> Option<String> {
        self.0.lock().ok()?.take()
    }
}

/// A panic on a background thread (the worker, the live stream) is reported through the
/// background channel while the TUI keeps running, so only the main thread's panic restores the
/// terminal and pops the keyboard flags; the other threads write nothing, since the screen is
/// the TUI's, and `noted` keeps the message for `run` to print afterwards.
fn restore_only_on_main(main: ThreadId, noted: Arc<BackgroundPanic>) {
    // The hooks chained since `forward_panic_hook`: ratatui's restore, then the original.
    let restoring = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if on_main(main) {
            // The panic message and the terminal restore come after this.
            pop_keyboard();
            restoring(info);
        } else {
            noted.note(info);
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
        Self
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
        Self
    }
}

impl Drop for BracketedPaste {
    fn drop(&mut self) {
        let _ = execute!(std::io::stdout(), DisableBracketedPaste);
    }
}

/// The terminal tells when it gets the focus back, so the theme can follow a switch
/// between light and dark made meanwhile. Off again when dropped.
struct FocusReports;

impl FocusReports {
    fn enable() -> Self {
        let _ = execute!(std::io::stdout(), EnableFocusChange);
        Self
    }
}

impl Drop for FocusReports {
    fn drop(&mut self) {
        let _ = execute!(std::io::stdout(), DisableFocusChange);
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

/// The real terminal, clipboard, editor, opener, state file and clock, for [`event_loop`].
struct Tty<'a> {
    terminal: &'a mut DefaultTerminal,
    mouse: MouseCapture,
    /// Whether the terminal answers when asked for its colours: one that stayed silent is
    /// not asked again.
    answers: bool,
    /// Over SSH, where each question waits for a round trip.
    over_ssh: bool,
    /// Whether it is Terminal.app: no underline styles, and gaps between rows of block glyphs.
    apple_terminal: bool,
}

impl Io for Tty<'_> {
    fn width(&mut self) -> Result<u16> {
        let size = self
            .terminal
            .size()
            .map_err(|e| Error::Terminal(e.to_string()))?;
        Ok(size.width)
    }

    fn draw(&mut self, app: &App) -> Result<FrameMap> {
        let mut map = None;
        self.terminal
            .draw(|frame| {
                map = Some(view::draw(frame, app));
                // Only on the way to the terminal: what a test reads of the frame stays text.
                let map = map.as_ref().expect("just drawn");
                view::terminal_app::to_terminal(
                    frame.buffer_mut(),
                    map,
                    self.apple_terminal,
                    app.chrome().theme().canvas(),
                );
            })
            .map_err(|e| Error::Terminal(e.to_string()))?;
        Ok(map.expect("ratatui calls the closure on every draw"))
    }

    fn poll(&mut self, wait: Duration) -> Result<bool> {
        event::poll(wait).map_err(|e| Error::Terminal(e.to_string()))
    }

    fn read(&mut self) -> Result<Event> {
        event::read().map_err(|e| Error::Terminal(e.to_string()))
    }

    fn terminal_theme(&mut self, idle: bool) -> Option<TerminalAnswer> {
        // Over SSH the loop would stop for a round trip every few seconds: only on focus.
        if !self.answers || (idle && self.over_ssh) {
            return None;
        }
        let answer = shared::theme::Theme::ask_terminal();
        // Only a terminal that cannot answer is given up on; a slow one is `Late`.
        if answer == TerminalAnswer::Silent {
            self.answers = false;
        }
        Some(answer)
    }

    fn set_mouse(&mut self, on: bool) {
        self.mouse.set(on);
    }

    fn copy(&mut self, text: String) {
        // OSC 52: the terminal puts it on the system clipboard, over ssh too. One that does
        // not speak it ignores it.
        let _ = execute!(std::io::stdout(), CopyToClipboard::to_clipboard_from(text));
    }

    fn open_url(&mut self, url: &OpenUrl) -> Result<()> {
        opener::spawn(opener::PROGRAM, url)
    }

    fn edit_in_editor(&mut self, app: &App, what: InEditor) -> Result<Option<String>> {
        edit_in_editor(self.terminal, app, what)
    }

    fn save_state(&mut self, state: &state::State) {
        state::save(state);
    }

    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}

/// Loads projects and tasks right here, as the worker does; see [`Load`].
#[cfg(test)]
pub(super) fn load(client: &Client, app: &mut App) -> Result<()> {
    Load::of(app).run(client)?.apply(app);
    Ok(())
}

/// Carries out an effect right here, as the input queue and the worker do; failures end up
/// in the footer. No reload goes through here: it is [`load`].
#[cfg(test)]
fn apply(
    client: &Client,
    app: &mut App,
    effect: Effect,
    edit: impl FnOnce(&App, InEditor) -> Result<Option<String>>,
) {
    let effect = match effect {
        Effect::EditInEditor(what) => match runtime::write::from_editor(app, what, edit) {
            Some(effect) => effect,
            None => return,
        },
        effect => effect,
    };
    let pending = runtime::write::begin(app, &effect);
    let writes = effect.writes();
    let outcome = effect.run(client);
    if let Some(after) = runtime::write::finish(app, &pending, outcome, writes) {
        match load(client, app) {
            Ok(()) => after.apply(app),
            Err(e) => app.set_status(e.localized(), true),
        }
    }
}

/// What the editor opens: the text, the prefix of its file's name and the notice that says
/// what it is.
struct EditorTarget {
    text: String,
    prefix: String,
    notice: String,
}

impl EditorTarget {
    /// The notes of a task, or the body of a comment of the open task, as the app has them.
    fn of(app: &App, what: InEditor, editor: &str) -> Result<Self> {
        let title = |task: &Task| nudo_core::text::escape_line(&task.title).into_owned();
        match what {
            InEditor::Notes(id) => {
                let task = app
                    .task(id)
                    .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?;
                Ok(Self {
                    text: task.notes_md.clone(),
                    prefix: format!("nudo-{}-", task.short_id()),
                    notice: fl!("tui-editing-notes", title = title(task), editor = editor),
                })
            }
            InEditor::Comment(id) => {
                let (comment, task) = app
                    .comment(id)
                    .zip(app.open_task())
                    .ok_or_else(|| Error::Invalid(fl!("tui-error-comment-not-found")))?;
                Ok(Self {
                    text: comment.body_md.clone(),
                    prefix: format!("nudo-{}-comment-", task.short_id()),
                    notice: fl!("tui-editing-comment", title = title(task), editor = editor),
                })
            }
        }
    }
}

/// Keeps SIGINT and SIGQUIT from killing nudo while it waits for the editor.
///
/// Without raw mode the terminal turns Ctrl+C into SIGINT for the whole foreground process
/// group. A terminal editor puts the terminal in raw mode itself, but a graphical one
/// (`code --wait`) does not, so nudo would die, leave the notes file behind and lose what
/// the editor saves later. The signals are not ignored (`SIG_IGN` would be inherited by the
/// editor, which could then not be interrupted either): a handler is installed once, which
/// `exec` resets to the default action in the child. While the guard lives, the handler does
/// nothing; the rest of the time it emulates the default action. Best effort: if the handler
/// cannot be installed, the guard does nothing. On other platforms it is empty.
struct QuietInterrupts;

#[cfg(unix)]
static INTERRUPTS: std::sync::OnceLock<Option<Arc<AtomicBool>>> = std::sync::OnceLock::new();

/// The flag of the handlers: `true` means "behave as the default action".
#[cfg(unix)]
fn interrupts_flag() -> Option<&'static Arc<AtomicBool>> {
    use signal_hook::consts::{SIGINT, SIGQUIT};
    use signal_hook::flag::register_conditional_default;

    INTERRUPTS
        .get_or_init(|| {
            let flag = Arc::new(AtomicBool::new(true));
            // `unregister` is never called: after it the signal would stay ignored.
            for signal in [SIGINT, SIGQUIT] {
                register_conditional_default(signal, Arc::clone(&flag)).ok()?;
            }
            Some(flag)
        })
        .as_ref()
}

impl QuietInterrupts {
    #[cfg(unix)]
    fn new() -> Self {
        if let Some(flag) = interrupts_flag() {
            flag.store(false, Ordering::SeqCst);
        }
        Self
    }

    #[cfg(not(unix))]
    fn new() -> Self {
        Self
    }
}

#[cfg(unix)]
impl Drop for QuietInterrupts {
    fn drop(&mut self) {
        if let Some(flag) = interrupts_flag() {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

/// The editor to run: `$VISUAL`, else `$EDITOR`, skipping one that is empty or only
/// spaces, else `vi`.
fn editor_from(visual: Option<String>, editor: Option<String>) -> String {
    [visual, editor]
        .into_iter()
        .flatten()
        .find(|e| !e.trim().is_empty())
        .unwrap_or_else(|| "vi".into())
}

/// The command that opens `path` in `editor`. On unix the editor goes through a shell, as
/// git does (`sh -c '<editor> "$@"' <editor> <path>`), so that quoting, such as a path
/// with spaces, and arguments work and the path reaches the editor as one argument.
#[cfg(unix)]
fn editor_command(editor: &str, path: &Path) -> Process {
    let mut command = Process::new("sh");
    command
        .arg("-c")
        .arg(format!("{editor} \"$@\""))
        .arg(editor)
        .arg(path);
    command
}

/// The command that opens `path` in `editor`: the editor split on whitespace, with the
/// path as its last argument.
#[cfg(not(unix))]
fn editor_command(editor: &str, path: &Path) -> Process {
    let mut words = editor.split_whitespace();
    let mut command = Process::new(words.next().unwrap_or("vi"));
    command.args(words).arg(path);
    command
}

/// Opens the notes or the comment in `$VISUAL`/`$EDITOR` (default `vi`) with the TUI
/// suspended. Returns the text if it changed. It goes through a private temporary file (see
/// [`notes_file`]) that is removed afterwards, whatever happens.
fn edit_in_editor(
    terminal: &mut DefaultTerminal,
    app: &App,
    what: InEditor,
) -> Result<Option<String>> {
    let editor = editor_from(std::env::var("VISUAL").ok(), std::env::var("EDITOR").ok());
    let target = EditorTarget::of(app, what, &editor)?;
    let path = notes_file(&target.prefix, &target.text)?;

    // Popped while still on the alternate screen, and pushed again once back on it.
    let enhanced = KEYBOARD_PUSHED.load(Ordering::SeqCst);
    pop_keyboard();
    let quiet = QuietInterrupts::new();
    let _ = disable_raw_mode();
    let _ = execute!(
        std::io::stdout(),
        DisableBracketedPaste,
        DisableFocusChange,
        LeaveAlternateScreen,
        Clear(ClearType::All),
        MoveTo(0, 0)
    );
    // A terminal editor covers this; a graphical one (e.g. `code --wait`) leaves the
    // terminal waiting, so say why and how to get back. This goes to the plain terminal,
    // not through ratatui, so the title's control characters are escaped here.
    // Only a notice: one that cannot be printed must not keep the editor from opening.
    let _ = writeln!(std::io::stdout().lock(), "{}", target.notice);
    let status = editor_command(&editor, &path).status();
    let _ = enable_raw_mode();
    drop(quiet);
    let _ = execute!(
        std::io::stdout(),
        EnterAlternateScreen,
        EnableBracketedPaste,
        EnableFocusChange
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

    // By path, not through a handle: many editors save by writing a new file and renaming
    // it over this one.
    let text = std::fs::read_to_string(&path).map_err(|e| {
        Error::Io(fl!(
            "cli-err-notes-read",
            path = path.display().to_string(),
            reason = e.to_string()
        ))
    });
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-exited",
                program = editor.as_str(),
                status = s.to_string()
            )));
        }
        Err(e) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-run",
                program = editor.as_str(),
                error = e.to_string()
            )));
        }
    }
    let text = text?;
    Ok((text != target.text).then_some(text))
}

/// How note files are named: `<prefix><6 random characters>.md`, so that `$EDITOR` picks
/// Markdown mode. They are created exclusively (an existing file or symlink at that name
/// is an error, never followed) and readable only by the user.
fn notes_builder(prefix: &str) -> tempfile::Builder<'_, 'static> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix).suffix(".md");
    builder
}

/// Writes `text` (a task's notes or a comment) to a new file in the temp dir for `$EDITOR`,
/// named `prefix` followed by random characters, so that the editor shows which task it is.
/// The file is closed, and removed when the returned path is dropped.
fn notes_file(prefix: &str, text: &str) -> Result<tempfile::TempPath> {
    let io = |e: std::io::Error| Error::Io(fl!("cli-err-notes-create", reason = e.to_string()));
    let mut file = notes_builder(prefix).tempfile().map_err(io)?;
    file.write_all(text.as_bytes()).map_err(io)?;
    Ok(file.into_temp_path())
}

/// Loads the theme the settings choose, before the terminal is touched. A
/// theme that does not load stops the TUI: `path: reason`, and how to get past it.
fn load_theme(config: &Config) -> Result<crate::theme::Loaded> {
    let name = config.tui_theme();
    let dir = crate::theme::user_dir();
    crate::theme::load(dir.as_deref(), crate::theme::Source::Name(name)).map_err(|e| {
        Error::Hinted {
            error: Box::new(Error::Config(e.to_string())),
            hint: theme_hint(name, config.tui_theme_source()),
        }
    })
}

/// How to get past a theme that does not load, by where its name came from. Unsetting the
/// setting does not help when it names the default theme, whose file of the user's is what
/// fails.
fn theme_hint(name: &str, source: nudo_core::config::Source) -> String {
    use nudo_core::config::Source;
    match source {
        _ if name == nudo_core::config::DEFAULT_TUI_THEME => fl!("theme-hint-default"),
        Source::Env => fl!("theme-hint-env"),
        Source::File => fl!("theme-hint-file"),
        Source::Default => fl!("theme-hint-default"),
    }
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
mod theme_hint_tests {
    use nudo_core::config::Source;

    use super::theme_hint;

    #[test]
    fn the_hint_follows_where_the_theme_name_came_from() {
        assert_eq!(theme_hint("mine", Source::Env), fl!("theme-hint-env"));
        assert_eq!(theme_hint("mine", Source::File), fl!("theme-hint-file"));
        assert_eq!(
            theme_hint("mine", Source::Default),
            fl!("theme-hint-default")
        );
        // The default theme fails because of the user's own file, wherever the name came from.
        for source in [Source::Env, Source::File, Source::Default] {
            assert_eq!(theme_hint("default", source), fl!("theme-hint-default"));
        }
        assert_ne!(fl!("theme-hint-env"), fl!("theme-hint-file"));
    }
}

#[cfg(test)]
mod panic_hook_tests {
    use std::io::Write;
    use std::process::Command;
    use std::sync::Arc;

    use super::{BackgroundPanic, forward_panic_hook, on_main, put_back, restore_only_on_main};

    const IN_CHILD: &str = "NUDO_TEST_BACKGROUND_PANIC";

    #[test]
    fn only_the_main_thread_restores_the_terminal() {
        let main = std::thread::current().id();
        assert!(on_main(main));
        assert!(!std::thread::spawn(move || on_main(main)).join().unwrap());
    }

    /// Only runs as the child of `a_background_panic_is_noted_not_printed`.
    #[test]
    #[ignore = "runs in a child process"]
    fn background_panic_child() {
        assert!(
            std::env::var_os(IN_CHILD).is_some(),
            "run through its parent"
        );
        let noted = Arc::new(BackgroundPanic::default());
        restore_only_on_main(std::thread::current().id(), noted.clone());
        let _ = std::thread::spawn(|| panic!("boom")).join();
        let message = noted.take().expect("the panic was noted");
        assert!(
            message.contains("boom") && message.contains("mod.rs"),
            "{message}"
        );
        writeln!(std::io::stdout().lock(), "{message}").unwrap();
    }

    /// Only runs as the child of `a_panic_after_run_reaches_the_original_hook`.
    #[test]
    #[ignore = "runs in a child process"]
    fn put_back_child() {
        assert!(
            std::env::var_os(IN_CHILD).is_some(),
            "run through its parent"
        );
        let original = forward_panic_hook();
        restore_only_on_main(std::thread::current().id(), Arc::default());
        put_back(original);
        let _ = std::thread::spawn(|| panic!("boom")).join();
    }

    #[test]
    fn a_panic_after_run_reaches_the_original_hook() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "tui::panic_hook_tests::put_back_child",
            ])
            .arg("--nocapture")
            .env(IN_CHILD, "1")
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert!(stderr.contains("boom"), "{stderr}");
    }

    #[test]
    fn a_background_panic_is_noted_not_printed() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "tui::panic_hook_tests::background_panic_child",
            ])
            .arg("--nocapture")
            .env(IN_CHILD, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stdout}\n{stderr}");
        assert!(stdout.contains("boom"), "{stdout}");
        assert!(!stderr.contains("boom"), "{stderr}");
    }
}

#[cfg(test)]
mod notes_file_tests {
    use std::path::Path;

    #[cfg(unix)]
    use super::editor_command;
    use super::{editor_from, notes_builder, notes_file};

    fn name(path: &Path) -> &str {
        path.file_name().unwrap().to_str().unwrap()
    }

    #[test]
    fn note_files_have_random_markdown_names() {
        let a = notes_file("nudo-abc123-", "x").unwrap();
        let b = notes_file("nudo-abc123-", "x").unwrap();
        assert_ne!(*a, *b);
        for file in [&a, &b] {
            let name = name(file);
            assert!(name.starts_with("nudo-abc123-"), "{name}");
            assert_eq!(file.extension(), Some("md".as_ref()), "{name}");
            assert!(name.len() > "nudo-abc123-.md".len(), "{name}");
            assert_eq!(file.parent(), Some(std::env::temp_dir().as_path()));
            assert_eq!(std::fs::read_to_string(file).unwrap(), "x");
        }
    }

    #[cfg(unix)]
    #[test]
    fn note_files_are_private() {
        use std::os::unix::fs::PermissionsExt;

        let file = notes_file("nudo-abc123-", "x").unwrap();
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{mode:o}");
    }

    #[test]
    fn note_files_go_when_dropped() {
        let file = notes_file("nudo-abc123-", "x").unwrap();
        let path = file.to_path_buf();
        assert!(path.exists());
        drop(file);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn note_files_do_not_follow_a_planted_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::write(&target, "secret").unwrap();
        std::os::unix::fs::symlink(&target, dir.path().join("nudo-x-.md")).unwrap();

        // No random part, so the name is the planted one.
        let err = notes_builder("nudo-x-")
            .rand_bytes(0)
            .tempfile_in(dir.path())
            .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists, "{err}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "secret");
    }

    /// Writes an executable script `dir/<name>` and returns its path.
    #[cfg(unix)]
    fn script(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn the_editor_falls_back_to_vi_when_unset_or_blank() {
        let some = |s: &str| Some(s.to_string());
        assert_eq!(editor_from(None, None), "vi");
        assert_eq!(editor_from(some(""), some("  ")), "vi");
        assert_eq!(editor_from(some(""), some("nano")), "nano");
        assert_eq!(editor_from(some("code -w"), some("nano")), "code -w");
    }

    /// Runs the editor on the file as `edit_in_editor` does. This one saves the way vim and
    /// many editors do, by renaming a new file over the old one.
    #[cfg(unix)]
    #[test]
    fn an_editor_that_replaces_the_file_is_read_back_and_cleaned_up() {
        let file = notes_file("nudo-abc123-", "original").unwrap();
        let status = editor_command(
            r#"sh -c 'printf edited > "$1.new" && mv "$1.new" "$1"' sh"#,
            &file,
        )
        .status()
        .unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "edited");

        let path = file.to_path_buf();
        let new = path.with_file_name(format!("{}.new", name(&path)));
        drop(file);
        assert!(!path.exists());
        assert!(!new.exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_editor_with_spaces_in_its_path_and_an_argument_runs() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("dir with space");
        std::fs::create_dir(&bin).unwrap();
        let ed = script(&bin, "ed", r#"printf %s "$1" > "$2""#);
        let file = notes_file("nudo-abc123-", "original").unwrap();

        let editor = format!("\"{}\" -w", ed.display());
        assert!(editor_command(&editor, &file).status().unwrap().success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "-w");
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_spaces_and_quotes_reaches_the_editor_whole() {
        let dir = tempfile::tempdir().unwrap();
        let ed = script(dir.path(), "ed", r#"printf %s "$#:$1" > "$1.out""#);
        let odd = dir.path().join("a b 'c' \"d\".md");
        std::fs::write(&odd, "").unwrap();

        let status = editor_command(&ed.display().to_string(), &odd)
            .status()
            .unwrap();
        assert!(status.success());
        let out = odd.with_file_name("a b 'c' \"d\".md.out");
        assert_eq!(
            std::fs::read_to_string(out).unwrap(),
            format!("1:{}", odd.display())
        );
    }
}

#[cfg(all(test, unix))]
mod interrupt_tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::sync::atomic::Ordering;

    use signal_hook::consts::SIGINT;

    use super::{QuietInterrupts, interrupts_flag};

    /// One test, so nothing else races on the global flag.
    #[test]
    fn nudo_survives_an_interrupt_the_editor_still_gets() {
        let quiet = QuietInterrupts::new();
        let flag = interrupts_flag().expect("the handlers are installed");
        assert!(!flag.load(Ordering::SeqCst));

        // Would kill this process without the guard.
        signal_hook::low_level::raise(SIGINT).unwrap();

        // The editor starts with the default action, so it does die.
        let status = Command::new("sh")
            .args(["-c", "kill -INT $$; exit 0"])
            .status()
            .unwrap();
        assert_eq!(status.signal(), Some(SIGINT));

        drop(quiet);
        assert!(flag.load(Ordering::SeqCst));
    }
}

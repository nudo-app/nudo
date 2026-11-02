//! Terminal UI: `nudo` with no arguments in a terminal, or `nudo tui`.

mod app;
mod dates;
mod keymap;
mod live;
mod markdown;
mod state;
mod text;
mod theme;
mod ui;
mod undo;

use std::net::Ipv4Addr;
use std::process::Command as Process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use chrono::Local;
use nudo_core::api::{Anchor, RenameProjectRequest, ReorderRequest};
use nudo_core::model::{NewTask, StatusFilter, Task, TaskCount, TaskFilter, TaskPatch};
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::MoveTo;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode, supports_keyboard_enhancement,
};
use ratatui::layout::Rect;
use uuid::Uuid;

use crate::client::Client;
use crate::config::Config;
use crate::error::{Error, Result};
use app::{App, Command, Done, Focus, Live, Mode, View};
use live::LiveEvent;
use undo::Undo;

/// Pause between reloads triggered by live events, so bursts reload once.
const RELOAD_DEBOUNCE: Duration = Duration::from_millis(300);
/// Longest stretch of key handling between two frames.
const FRAME_BUDGET: Duration = Duration::from_millis(50);

pub fn run(client: &Client, config: &Config, home_project: Option<Uuid>, all: bool) -> Result<()> {
    let mut app = App::new(
        home_project,
        Local::now().date_naive(),
        server_label(config.server()),
    );
    if all {
        app.view = View::All;
    }
    app.theme = theme::Theme::detect();
    app.sidebar = state::load().sidebar;
    load(client, &mut app)?;
    let events = live::spawn(
        config.server().to_string(),
        config.token().map(String::from),
    );

    let mut terminal = ratatui::try_init()
        .map_err(|e| Error::Terminal(fl!("tui-error-terminal", error = e.to_string())))?;
    let _paste = BracketedPaste::enable();
    let keyboard = KeyboardEnhancement::enable();
    let result = event_loop(&mut terminal, client, &mut app, &events);
    // Still on the alternate screen, where the flags were pushed: the stack of the main
    // screen is another one.
    drop(keyboard);
    ratatui::restore();
    result
}

/// Whether the keyboard enhancement flags are pushed on the terminal right now.
static KEYBOARD_PUSHED: AtomicBool = AtomicBool::new(false);

/// Asks the terminal to tell `shift+enter` from `enter` (the kitty keyboard protocol),
/// when it speaks it; the other keys for a new line work either way. Popped again when
/// dropped, on a panic and around the editor, so that no exit leaves the shell
/// receiving escape sequences for its keys.
struct KeyboardEnhancement;

impl KeyboardEnhancement {
    fn enable() -> Self {
        if supports_keyboard_enhancement().unwrap_or(false) {
            push_keyboard();
            // The panic message and the terminal restore come after this.
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                pop_keyboard();
                previous(info);
            }));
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

fn event_loop(
    terminal: &mut DefaultTerminal,
    client: &Client,
    app: &mut App,
    events: &std::sync::mpsc::Receiver<LiveEvent>,
) -> Result<()> {
    let mut dirty = false;
    let mut last_reload = Instant::now();
    // Drawing builds every row, so it only happens when something changed.
    let mut redraw = true;
    // Saved as soon as it changes, so it survives the UI being killed.
    let mut sidebar = app.sidebar;
    let mut mouse = MouseCapture::default();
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
        let day = app.today;
        redraw |= app.tick(
            Instant::now(),
            Local::now().date_naive(),
            app.sidebar && app.sidebar_fits,
        );
        if app.today != day {
            // The overdue counts of the sidebar come from the server for the new day.
            execute(terminal, client, app, Command::Reload);
            last_reload = Instant::now();
            redraw = true;
        }
        // Terminals turn the wheel into arrow keys, which would change the view in the
        // sidebar. Captured, it arrives as mouse events, which scroll it; elsewhere it
        // stays off, so the wheel moves the list and text can be selected.
        mouse.set(app.focus == Focus::Sidebar);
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
        let mut batch = None;
        // One reload for the whole batch: a held key going through the views asks for many.
        let mut reload = false;
        while !app.quit
            && batch.is_none_or(|start: Instant| start.elapsed() < FRAME_BUDGET)
            && event::poll(wait).map_err(|e| Error::Terminal(e.to_string()))?
        {
            wait = Duration::ZERO;
            batch.get_or_insert_with(Instant::now);
            let event = event::read().map_err(|e| Error::Terminal(e.to_string()))?;
            // Any other event, a resize included, may change the screen.
            redraw |= match &event {
                Event::Mouse(mouse) => app.handle_mouse(mouse.kind),
                _ => true,
            };
            if let Event::Paste(text) = &event {
                app.handle_paste(text);
            }
            if let Event::Key(key) = event
                && key.kind == KeyEventKind::Press
                && let Some(command) = app.handle_key(key)
            {
                if command == Command::Reload {
                    reload = true;
                } else {
                    execute(terminal, client, app, command);
                    last_reload = Instant::now();
                }
            }
        }
        if reload {
            execute(terminal, client, app, Command::Reload);
            last_reload = Instant::now();
        }

        while let Ok(event) = events.try_recv() {
            redraw = true;
            match event {
                LiveEvent::Connected => {
                    app.live = Live::Connected;
                    // On every connection: it may be a new server after a deploy.
                    app.server_version = client.health().ok().map(|health| health.version);
                }
                LiveEvent::Disconnected(why) => {
                    app.live = Live::Offline(why);
                    app.server_version = None;
                }
                LiveEvent::Changed => dirty = true,
                LiveEvent::Task(change) => {
                    app.queue_change(change);
                    dirty = true;
                }
            }
        }
        if dirty && last_reload.elapsed() >= RELOAD_DEBOUNCE {
            dirty = false;
            redraw = true;
            last_reload = Instant::now();
            match load(client, app) {
                Ok(()) => app.apply_changes(Instant::now()),
                Err(e) => app.set_status(e.localized(), true),
            }
        }
    }
    Ok(())
}

/// Loads projects and tasks: the open ones, those completed since yesterday and, while
/// the Completed section shows, a page of the older ones for the current view.
pub(super) fn load(client: &Client, app: &mut App) -> Result<()> {
    if app.inbox().is_none() {
        // Created on first use; asking for it makes it show in the sidebar from the start.
        client.inbox()?;
    }
    let projects = client.projects(Some(app.today))?;
    let since = app
        .yesterday()
        .and_hms_opt(0, 0, 0)
        .and_then(|t| t.and_local_timezone(Local).earliest())
        .map(|t| t.to_utc());

    let mut tasks = client.tasks(&TaskFilter {
        status: StatusFilter::All,
        completed_since: since,
        ..Default::default()
    })?;
    app.older = TaskCount::default();
    if let Some(since) = since {
        let mut older = TaskFilter {
            status: StatusFilter::Completed,
            completed_before: Some(since),
            ..Default::default()
        };
        app.older = client.count_tasks(&older)?;
        if app.done == Done::All {
            if let View::Project(id) = app.view {
                older.project_id = Some(id);
            }
            older.limit = Some(app.older_limit);
            tasks.extend(client.tasks(&older)?);
        }
    }
    // Only the header needs them, so a server that can't answer costs just the path.
    if let Ok(paths) = client.project_paths(&nudo_core::machine_name()) {
        app.set_paths(paths);
    }
    app.set_data(projects, tasks);
    Ok(())
}

/// Carries out a command, reloads once and selects what it added; failures
/// end up in the footer.
fn execute(terminal: &mut DefaultTerminal, client: &Client, app: &mut App, command: Command) {
    apply(client, app, command, |client, app, id| {
        edit_notes(terminal, client, app, id)
    });
}

/// [`execute`] without the terminal, which only editing notes in `$EDITOR` needs.
fn apply(
    client: &Client,
    app: &mut App,
    command: Command,
    edit_notes: impl FnOnce(&Client, &App, Uuid) -> Result<Option<String>>,
) {
    // Whose events are not news: the task this command writes, whatever the route.
    let mut written = match command {
        Command::SetDone(id, _)
        | Command::SetTitle(id, _)
        | Command::SetDue(id, _)
        | Command::SetDueDate(id, _)
        | Command::EditNotes(id)
        | Command::SetNotes(id, _)
        | Command::Move(id, _)
        | Command::Delete(id)
        | Command::Reorder(id, _) => Some(id),
        _ => None,
    };
    let mut select = None;
    let mut select_moved = None;
    let mut added = false;
    // What `u` will revert, kept only if the command worked.
    let mut undo = None;
    let result = match command {
        Command::Reload => Ok(None),
        Command::SetDone(id, done) => {
            let before = app.task(id).map(|t| t.completed_at);
            let changed = if done {
                client.complete(id, None)
            } else {
                client.uncomplete(id)
            };
            changed.map(|t| {
                undo = before.map(|completed_at| Undo::Done { id, completed_at });
                Some(undoable(if done {
                    fl!("tui-task-done", title = t.title)
                } else {
                    fl!("tui-task-reopened", title = t.title)
                }))
            })
        }
        Command::Add {
            project,
            parent,
            title,
            due_today,
            due,
        } => add(client, app, project, parent, title, due_today, due).map(|task| {
            written = Some(task.id);
            select = Some(task.id);
            added = true;
            Some(fl!("tui-task-added", id = task.short_id()))
        }),
        Command::SetTitle(id, title) => patch(
            client,
            id,
            TaskPatch {
                title: Some(title),
                ..Default::default()
            },
        )
        .map(|_| None),
        Command::SetDue(id, raw) => parse_due(&raw, app)
            .and_then(|due| set_due(client, app, id, due))
            .map(|change| {
                let (entry, message) = change?;
                undo = Some(entry);
                Some(message)
            }),
        Command::SetDueDate(id, date) => set_due(client, app, id, Some(date)).map(|change| {
            let (entry, message) = change?;
            undo = Some(entry);
            Some(message)
        }),
        Command::EditNotes(id) => edit_notes(client, app, id),
        Command::SetNotes(id, notes) => set_notes(client, app, id, notes),
        Command::Move(id, project) => {
            let before = app.task(id).map(|t| t.project_id);
            patch(
                client,
                id,
                TaskPatch {
                    project_id: Some(project),
                    ..Default::default()
                },
            )
            .map(|_| {
                undo = before
                    .filter(|before| *before != project)
                    .map(|project| Undo::Moved { id, project });
                Some(undoable(fl!(
                    "tui-task-moved",
                    project = app.project_name(project)
                )))
            })
        }
        Command::Delete(id) => client.delete_task(id).map(|_| {
            undo = Some(Undo::Deleted { id });
            Some(undoable(fl!("tui-task-deleted")))
        }),
        Command::Reorder(id, anchor) => {
            let request = match anchor {
                Anchor::After(id) => ReorderRequest::after(id),
                Anchor::Before(id) => ReorderRequest::before(id),
            };
            client.reorder(id, &request).map(|_| {
                select_moved = Some(id);
                None
            })
        }
        Command::Undo => match app.undo.pop() {
            None => Ok(Some(fl!("tui-nothing-to-undo"))),
            Some(entry) => entry.revert(client).map(|task| {
                written = Some(task.id);
                if matches!(entry, Undo::Deleted { .. }) {
                    select = Some(task.id);
                }
                Some(if app.undo.is_empty() {
                    fl!("tui-undone", what = entry.label())
                } else {
                    fl!("tui-undone-more", what = entry.label())
                })
            }),
        },
        Command::RenameProject(id, name) => client
            .rename_project(id, &RenameProjectRequest { name })
            .map(|project| Some(fl!("tui-project-renamed", name = project.name))),
        Command::AskDeleteProject(id) => ask_delete_project(client, app, id),
        Command::DeleteProject(id) => delete_project(client, app, id),
    };
    // Even when it failed: the request may have gone through. Noted before the reload,
    // and the events of this write are read after it.
    if let Some(id) = written {
        app.note_own_write(id, Instant::now());
    }
    match result {
        Ok(message) => {
            if let Some(entry) = undo {
                app.push_undo(entry);
            }
            // A plain reload keeps the message set by the key that asked for it.
            if let Some(message) = message {
                app.set_status(message, false);
            }
            // Before loading: if that fails the task exists, and the text left in the
            // input would add it twice.
            if added {
                app.added();
            }
            match load(client, app) {
                Ok(()) => {
                    if let Some(id) = select {
                        app.select_added(id);
                    }
                    if let Some(id) = select_moved {
                        app.select_moved(id);
                    }
                }
                Err(e) => app.set_status(e.localized(), true),
            }
        }
        Err(e) => app.set_status(e.localized(), true),
    }
}

/// Tells that the change can be taken back.
fn undoable(message: String) -> String {
    fl!("tui-undoable", message = message)
}

/// Asks before deleting a project with tasks, counted on the server because only part of
/// the completed ones are loaded here. With none there is nothing to lose, so it just goes.
fn ask_delete_project(client: &Client, app: &mut App, id: Uuid) -> Result<Option<String>> {
    let count = |status| {
        let filter = TaskFilter {
            project_id: Some(id),
            status,
            ..Default::default()
        };
        client.count_tasks(&filter).map(|count| count.total)
    };
    let (open, completed) = (count(StatusFilter::Open)?, count(StatusFilter::Completed)?);
    if open + completed == 0 {
        return delete_project(client, app, id);
    }
    app.mode = Mode::ConfirmDeleteProject {
        id,
        name: app.project_name(id).into_owned(),
        open,
        completed,
    };
    Ok(None)
}

fn delete_project(client: &Client, app: &mut App, id: Uuid) -> Result<Option<String>> {
    client.delete_project(id)?;
    let message = fl!("tui-project-deleted", name = app.project_name(id));
    app.leave_project(id);
    Ok(Some(message))
}

fn add(
    client: &Client,
    app: &App,
    project: Option<Uuid>,
    parent: Option<Uuid>,
    title: String,
    due_today: bool,
    due: Option<chrono::NaiveDate>,
) -> Result<Task> {
    let project_id = match project.or(app.inbox()) {
        Some(id) => id,
        None => client.inbox()?.id,
    };
    client.add_task(&NewTask {
        project_id,
        parent_id: parent,
        title,
        notes_md: String::new(),
        due_date: due.or(due_today.then_some(app.today)),
    })
}

fn patch(client: &Client, id: Uuid, patch: TaskPatch) -> Result<Task> {
    client.edit_task(&id.to_string(), &patch)
}

/// Sets or clears a due date. Returns what `u` reverts and the status message, or
/// `None` when the date was already that one.
fn set_due(
    client: &Client,
    app: &App,
    id: Uuid,
    due: Option<chrono::NaiveDate>,
) -> Result<Option<(Undo, String)>> {
    let before = app.task(id).map(|t| t.due_date);
    patch(
        client,
        id,
        TaskPatch {
            due_date: Some(due),
            ..Default::default()
        },
    )?;
    Ok(before.filter(|before| *before != due).map(|before| {
        let message = undoable(match due {
            Some(date) => fl!("tui-due-set", date = date.to_string()),
            None => fl!("tui-due-cleared"),
        });
        (Undo::Due { id, due: before }, message)
    }))
}

/// Empty clears the date.
fn parse_due(raw: &str, app: &App) -> Result<Option<chrono::NaiveDate>> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(nudo_core::due::parse_due(raw, app.today)?))
}

/// Saves notes typed in the TUI, as they are.
fn set_notes(client: &Client, app: &App, id: Uuid, notes: String) -> Result<Option<String>> {
    let task = app
        .task(id)
        .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?;
    if notes == task.notes_md {
        return Ok(None);
    }
    patch(
        client,
        id,
        TaskPatch {
            notes_md: Some(notes),
            ..Default::default()
        },
    )?;
    Ok(Some(fl!("tui-notes-saved")))
}

/// Opens the notes in `$VISUAL`/`$EDITOR` (default `vi`) with the TUI suspended.
fn edit_notes(
    terminal: &mut DefaultTerminal,
    client: &Client,
    app: &App,
    id: Uuid,
) -> Result<Option<String>> {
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
    // terminal waiting, so say why and how to get back.
    println!(
        "{}",
        fl!(
            "tui-editing-notes",
            title = task.title.as_str(),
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
    if notes == task.notes_md {
        return Ok(None);
    }
    patch(
        client,
        id,
        TaskPatch {
            notes_md: Some(notes),
            ..Default::default()
        },
    )?;
    Ok(Some(fl!("tui-notes-saved")))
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

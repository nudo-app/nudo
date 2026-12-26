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
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

use chrono::{Local, NaiveDate};
use crossterm::clipboard::CopyToClipboard;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, Event,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::supports_keyboard_enhancement;

use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use app::frame_map::FrameMap;
use app::{App, LoadState, View};
use ratatui::text::Line;
use runtime::editor::{edit_in_editor, pop_keyboard, push_keyboard};
use runtime::event_loop::{Io, Startup, Terminal, event_loop};
use runtime::exe_watch::ExeWatch;
#[cfg(test)]
use runtime::load::Load;
use runtime::msg::Background;
use runtime::terminal_ground::{self, TerminalGround};
use runtime::update_check::UpdateCheck;
use runtime::worker::Worker;
pub use runtime::worker::{FindHome, Home, ResolvePlace};
use runtime::{follow, live, opener, settings, state, terminal_colours, update_check};
#[cfg(test)]
use shared::effect::Effect;
use shared::effect::InEditor;
use shared::links::OpenUrl;
use shared::resume::Resume;
use shared::theme::{TerminalAnswer, Theme};
use shared::update::Update;
use view::markdown::render_rows;

/// `md` as Markdown lines no wider than `width`, drawn with the colours of `styles`, for
/// the CLI's `show` and `comment ls`. Links are shown as text, with nothing to open.
pub(crate) fn markdown_lines(
    md: &str,
    width: usize,
    styles: &crate::theme::Styles,
    light: bool,
    truecolor: bool,
) -> Vec<Line<'static>> {
    let theme = shared::theme::Theme::for_styles(styles, light, truecolor);
    let refs = shared::links::TaskRefs::default();
    render_rows(md, width, theme, &refs)
        .rows
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// What the TUI starts on besides the project: every project with `--all`, and what the
/// welcome says depends on whether it follows the terminal in focus.
fn start_view(app: &mut App, all: bool, following: bool) {
    if all {
        app.open_view(View::All);
    }
    app.set_following(following);
}

/// `places`: creates the project of a git repo that has none, for `follow`.
/// `follow`: a file where another program writes the directory the user is at; see
/// [`follow`].
pub fn run(
    client: &Client,
    config: &Config,
    find_home: FindHome,
    places: Option<ResolvePlace>,
    all: bool,
    follow: Option<PathBuf>,
) -> Result<()> {
    let loaded = load_theme(config)?;
    let mut app = App::new(
        None,
        Local::now().date_naive(),
        server_label(config.server()),
    );
    start_view(&mut app, all, follow.is_some());
    app.set_load_state(LoadState::Loading);
    // After an update this is the TUI that replaced the one that was open: back to its view.
    if let Some(at) = runtime::resume::take(std::env::var_os(runtime::resume::ENV).as_deref()) {
        app.set_resume(at);
    }
    let ground = config.tui_background()?;
    let (detected, answer) = terminal_colours::detect_terminal();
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
    remember(&mut app, state::load(), config);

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
    let mut worker = Worker::spawn(client.clone(), background.sender()).with_places(places);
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
            ground: TerminalGround::default(),
            answers: !matches!(answer, TerminalAnswer::Silent),
            over_ssh: runtime::opener::over_ssh(|name| std::env::var_os(name)),
            apple_terminal: !view::hyperlink::knows_underline_styles(|name| std::env::var_os(name)),
        };
        event_loop(
            &mut tty,
            &mut app,
            &mut worker,
            Startup {
                background,
                start_live,
                theme: loaded,
                terminal: Terminal { detected, ground },
                exe_watch: ExeWatch::of_this_nudo(),
                update_check: Some(UpdateCheck::github()),
            },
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

/// Puts in `app` what the last run left in `tui.json`, and decides by how this `nudo` was
/// installed whether to show the release notes (ADR 0162) and to look for a newer version
/// (ADR 0161).
fn remember(app: &mut App, remembered: state::State, config: &Config) {
    app.set_sidebar(remembered.sidebar);
    app.set_ids(remembered.ids);
    app.set_folded(remembered.folded);
    app.set_factory_layout(remembered.factory_layout);
    app.set_factory(remembered.factory);
    app.set_news_seen(remembered.last_news_seen);
    let channel = crate::install_channel::detect();
    // A development build, or an archive downloaded by hand, has no release notes of its own.
    let opens = channel != crate::install_channel::Channel::Unknown;
    app.start_news(shared::news::RELEASES, nudo_core::VERSION, opens);
    let checking = update_check::enabled(
        config.update_check(),
        std::env::var_os(update_check::OPT_OUT).as_deref(),
    );
    app.set_update(
        Update::new(
            remembered.latest_version,
            remembered.last_update_check,
            checking.then_some(channel),
        )
        .installed_by(channel)
        .with_nudod(crate::install_channel::nudod_installed()),
    );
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
            terminal_ground::reset();
            restoring(info);
        } else {
            noted.note(info);
        }
    }));
}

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
    /// The terminal's background, set to the theme's and cleared as it is dropped.
    ground: TerminalGround,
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
        self.ground.follow(app.chrome().theme().canvas_rgb());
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
        // With nudo's own background set, the answer would be nudo's own colours.
        if self.ground.is_set() || !self.answers || (idle && self.over_ssh) {
            return None;
        }
        let answer = terminal_colours::ask_terminal();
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

    fn upgrade(&mut self, at: &Resume) -> Result<()> {
        runtime::upgrade::upgrade_and_relaunch(self.terminal, at)
    }

    fn relaunch(&mut self, at: &Resume) -> Result<()> {
        runtime::upgrade::relaunch_only(self.terminal, at)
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

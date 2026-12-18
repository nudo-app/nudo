//! A fake terminal that plays a script, over a real worker and server, to run the event
//! loop in tests (see `event_loop.rs`).
//!
//! Time is real. Steps wait for what the loop draws or asks, never for a fixed time, so that
//! no assertion depends on how threads are scheduled.

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use nudo_core::model::NewTask;
use ratatui::crossterm::event::Event;

use super::*;
use crate::client::Client;
use crate::client::tests::nudod;
use crate::error::{Error, Result};
use crate::tui::app::LoadState;
use crate::tui::app::frame_map::FrameMap;
use crate::tui::runtime::event_loop::{Io, event_loop};
use crate::tui::runtime::live::LiveEvent;
use crate::tui::runtime::msg::{Background, BgMsg};
use crate::tui::runtime::state::State;
use crate::tui::runtime::worker::{Request, Response, Worker, serve};
use crate::tui::shared::effect::InEditor;
use crate::tui::shared::links::OpenUrl;
use crate::tui::shared::theme::TerminalAnswer;

/// How long a step may wait for the loop before the test fails.
const PATIENCE: Duration = Duration::from_secs(10);
/// How long a whole run may take, so that a loop that stops reading the script fails
/// instead of hanging.
const RUN_LIMIT: Duration = Duration::from_secs(30);
pub(super) const WIDTH: u16 = 120;
pub(super) const HEIGHT: u16 = 31;

/// What the worker was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sent {
    FindHome,
    Place,
    Load,
    Effect,
    Search,
    Subtasks,
    Health,
}

impl Sent {
    fn of(request: &Request) -> Self {
        match request {
            Request::FindHome(_) => Self::FindHome,
            Request::Place(..) => Self::Place,
            Request::Load { .. } => Self::Load,
            Request::Effect(_) => Self::Effect,
            Request::Search(_) => Self::Search,
            Request::Subtasks(_) => Self::Subtasks,
            Request::Health => Self::Health,
        }
    }
}

/// Every request the worker was asked, in order.
pub(super) type Log = Arc<Mutex<Vec<Sent>>>;

pub(super) fn count(log: &Log, sent: Sent) -> usize {
    log.lock().unwrap().iter().filter(|&&s| s == sent).count()
}

/// How a test steers the worker of a [`Session`].
#[derive(Clone, Default)]
struct Controls {
    log: Log,
    /// While set, every write is answered with a failure, once the test lets it.
    fail: Arc<AtomicBool>,
    /// Once set, the thread ends at its next request, which it logs and leaves unanswered.
    stop: Arc<AtomicBool>,
}

/// A worker over `client` that logs every request and answers through `answers`, as
/// `controls` steer it. A failure waits for `answer` to let it go.
fn logged_worker(
    client: Client,
    answers: Sender<BgMsg>,
    controls: Controls,
    answer: Receiver<()>,
) -> Worker {
    let Controls { log, fail, stop } = controls;
    Worker::on_thread(answers, move |requests, answers| {
        for request in requests {
            let sent = Sent::of(&request);
            log.lock().unwrap().push(sent);
            if stop.load(Ordering::SeqCst) {
                return;
            }
            if sent == Sent::Effect && fail.load(Ordering::SeqCst) {
                let _ = answer.recv();
                let failed = Response::Done(Box::new(Err(Error::Invalid("no".into()))));
                if answers.send(failed.into()).is_err() {
                    return;
                }
                continue;
            }
            // One at a time and in order, as the worker thread serves them.
            let (one, only) = mpsc::channel();
            one.send(request).unwrap();
            drop(one);
            serve(&client, &only, answers);
        }
    })
}

/// What the fake terminal does when the loop polls it.
pub(super) enum Step {
    /// An event for the loop to read.
    Event(Event),
    /// Something done in between, such as a change by another client.
    Do(Box<dyn FnOnce(&mut FakeIo)>),
    /// Waits for the loop to get somewhere, at most [`PATIENCE`].
    Until(String, Box<dyn Fn(&FakeIo) -> bool>),
}

pub(super) fn press(c: char) -> Step {
    press_key(KeyCode::Char(c))
}

pub(super) fn press_key(code: KeyCode) -> Step {
    Step::Event(Event::Key(key(code)))
}

pub(super) fn interrupt() -> Step {
    Step::Event(Event::Key(ctrl('c')))
}

pub(super) fn act(action: impl FnOnce(&mut FakeIo) + 'static) -> Step {
    Step::Do(Box::new(action))
}

pub(super) fn until(what: &str, done: impl Fn(&FakeIo) -> bool + 'static) -> Step {
    Step::Until(what.to_string(), Box::new(done))
}

pub(super) fn shows(text: impl Into<String>) -> Step {
    let text = text.into();
    until(&format!("{text:?} on screen"), move |io| {
        io.screen.contains(&text)
    })
}

/// The keys crossterm makes of a late answer of the terminal to the question for its
/// colours, `ESC ] 11 ; rgb:2121/2525/2b2b` and the terminator, ST or BEL.
pub(super) fn late_reply(bel: bool) -> Vec<Step> {
    let mut events = vec![Step::Event(Event::Key(alt(']')))];
    events.extend("11;rgb:2121/2525/2b2b".chars().map(press));
    events.push(if bel {
        Step::Event(Event::Key(ctrl('g')))
    } else {
        Step::Event(Event::Key(alt('\\')))
    });
    events
}

/// Lets the loop run for `time`.
pub(super) fn pause(time: Duration) -> Step {
    until("the end of a pause", move |io| io.waited() >= time)
}

/// A terminal that plays a script and keeps what the loop did to it.
pub(super) struct FakeIo {
    terminal: Terminal<TestBackend>,
    started: Instant,
    /// The text of the last frame drawn.
    pub(super) screen: String,
    pub(super) draws: usize,
    pub(super) last_draw: Instant,
    script: VecDeque<Step>,
    /// Since when the step at the front has been waited for.
    since: Option<Instant>,
    mouse: bool,
    /// Every time mouse capture went on or off.
    pub(super) mouse_changes: Vec<bool>,
    /// What the terminal answers when asked for its colours again.
    pub(super) terminal_theme: Option<crate::tui::shared::theme::Theme>,
    /// While set, it answers late instead.
    pub(super) terminal_late: bool,
    /// Every time it was asked, whether for the periodic check or not.
    pub(super) terminal_asked: Vec<bool>,
    /// Whether mouse capture was on each time the editor was opened.
    pub(super) mouse_in_the_editor: Vec<bool>,
    pub(super) copied: Vec<String>,
    /// Every address given to the opener.
    pub(super) opened: Vec<String>,
    /// While set, the opener fails to start.
    pub(super) opener_fails: bool,
    pub(super) states: Vec<State>,
    pub(super) today: NaiveDate,
    /// What the editor leaves in the notes.
    pub(super) notes: Option<String>,
    /// Everything the editor was opened on.
    pub(super) edited: Vec<InEditor>,
    /// The events typed and not read yet when the editor last opened, which go to it.
    pub(super) typed_in_the_editor: Vec<Event>,
    /// Where the TUI was each time it was asked to update and relaunch.
    pub(super) upgraded: Vec<crate::tui::shared::resume::Resume>,
    /// Where the TUI was each time it was asked to start again without updating.
    pub(super) relaunched: Vec<crate::tui::shared::resume::Resume>,
    /// Why the update or the relaunch that is asked for fails, while set.
    pub(super) upgrade_error: Option<String>,
}

impl FakeIo {
    /// Whether any cell of the last frame is drawn in `color` as its foreground.
    pub(super) fn draws_in(&self, color: ratatui::style::Color) -> bool {
        self.terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .any(|cell| cell.fg == color)
    }

    fn new(script: Vec<Step>) -> Self {
        Self {
            terminal: Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap(),
            started: Instant::now(),
            screen: String::new(),
            draws: 0,
            last_draw: Instant::now(),
            script: script.into(),
            since: None,
            mouse: false,
            mouse_changes: Vec::new(),
            terminal_theme: None,
            terminal_late: false,
            terminal_asked: Vec::new(),
            mouse_in_the_editor: Vec::new(),
            copied: Vec::new(),
            opened: Vec::new(),
            opener_fails: false,
            states: Vec::new(),
            today: day(TODAY),
            notes: None,
            edited: Vec::new(),
            typed_in_the_editor: Vec::new(),
            upgraded: Vec::new(),
            relaunched: Vec::new(),
            upgrade_error: None,
        }
    }

    /// How long the step at the front has been waited for.
    fn waited(&self) -> Duration {
        self.since.map_or(Duration::ZERO, |since| since.elapsed())
    }

    /// Puts events at the front of the script, for the loop to read next.
    /// Whether a cell of the last frame has `bg` as its background.
    pub(super) fn has_background(&self, bg: ratatui::style::Color) -> bool {
        let buffer = self.terminal.backend().buffer();
        buffer.content().iter().any(|cell| cell.bg == bg)
    }

    pub(super) fn then(&mut self, events: Vec<Event>) {
        for event in events.into_iter().rev() {
            self.script.push_front(Step::Event(event));
        }
    }
}

impl Io for FakeIo {
    fn width(&mut self) -> Result<u16> {
        // Asked once a turn, whether the loop reads the script or not.
        assert!(
            self.started.elapsed() < RUN_LIMIT,
            "the loop ran for {RUN_LIMIT:?} without getting through its script:\n{}",
            self.screen
        );
        Ok(self.terminal.backend().buffer().area.width)
    }

    fn draw(&mut self, app: &App) -> Result<FrameMap> {
        let mut map = None;
        self.terminal
            .draw(|frame| map = Some(view::draw(frame, app)))
            .unwrap();
        self.screen = buffer_text(self.terminal.backend().buffer());
        self.draws += 1;
        self.last_draw = Instant::now();
        Ok(map.expect("a frame"))
    }

    fn poll(&mut self, wait: Duration) -> Result<bool> {
        loop {
            match self.script.pop_front() {
                None => panic!("the script is over and the loop goes on:\n{}", self.screen),
                Some(event @ Step::Event(_)) => {
                    self.script.push_front(event);
                    return Ok(true);
                }
                Some(Step::Do(action)) => action(self),
                Some(Step::Until(what, done)) => {
                    if done(self) {
                        self.since = None;
                        continue;
                    }
                    let since = *self.since.get_or_insert_with(Instant::now);
                    assert!(
                        since.elapsed() < PATIENCE,
                        "still waiting for {what}:\n{}",
                        self.screen
                    );
                    self.script.push_front(Step::Until(what, done));
                    std::thread::sleep(wait.min(Duration::from_millis(10)));
                    return Ok(false);
                }
            }
        }
    }

    fn read(&mut self) -> Result<Event> {
        match self.script.pop_front() {
            Some(Step::Event(event)) => Ok(event),
            _ => panic!("read with no event at the front of the script"),
        }
    }

    fn set_mouse(&mut self, on: bool) {
        if on != self.mouse {
            self.mouse = on;
            self.mouse_changes.push(on);
        }
    }

    fn copy(&mut self, text: String) {
        self.copied.push(text);
    }

    fn open_url(&mut self, url: &OpenUrl) -> Result<()> {
        if self.opener_fails {
            return Err(Error::Io("xdg-open: not found".into()));
        }
        self.opened.push(url.as_str().to_owned());
        Ok(())
    }

    fn edit_in_editor(&mut self, _: &App, what: InEditor) -> Result<Option<String>> {
        self.edited.push(what);
        self.mouse_in_the_editor.push(self.mouse);
        // The editor has the terminal: what comes in while it is open goes to it.
        self.typed_in_the_editor = (self.script.iter())
            .map_while(|step| match step {
                Step::Event(event) => Some(event.clone()),
                _ => None,
            })
            .collect();
        Ok(self.notes.take())
    }

    fn upgrade(&mut self, at: &crate::tui::shared::resume::Resume) -> Result<()> {
        self.upgraded.push(at.clone());
        match &self.upgrade_error {
            Some(why) => Err(Error::Io(why.clone())),
            None => Ok(()),
        }
    }

    fn relaunch(&mut self, at: &crate::tui::shared::resume::Resume) -> Result<()> {
        self.relaunched.push(at.clone());
        match &self.upgrade_error {
            Some(why) => Err(Error::Io(why.clone())),
            None => Ok(()),
        }
    }

    fn save_state(&mut self, state: &State) {
        self.states.push(state.clone());
    }

    fn today(&self) -> NaiveDate {
        self.today
    }

    fn terminal_theme(&mut self, idle: bool) -> Option<TerminalAnswer> {
        self.terminal_asked.push(idle);
        if self.terminal_late {
            return Some(TerminalAnswer::Late);
        }
        self.terminal_theme.map(TerminalAnswer::Colours)
    }
}

/// A server with tasks in its inbox, and a TUI about to start there as `tui::run` starts
/// it, without the sidebar so that no logo is drawn.
pub(super) struct Session {
    pub(super) client: Client,
    pub(super) inbox: ProjectId,
    pub(super) app: App,
    pub(super) worker: Worker,
    pub(super) log: Log,
    /// Makes the worker fail the writes, each once [`Self::answer_write`] lets it.
    pub(super) fail: Arc<AtomicBool>,
    pub(super) answer_write: Sender<()>,
    /// Ends the worker thread at its next request, which goes unanswered.
    pub(super) stop: Arc<AtomicBool>,
    /// What the live stream sends, once the loop has opened it.
    pub(super) live: Sender<LiveEvent>,
    live_events: Receiver<LiveEvent>,
    pub(super) live_started: Rc<Cell<bool>>,
    /// The channel the worker answers through.
    background: Background,
    /// Sends to the loop as a thread in the background does, such as `--follow`'s.
    pub(super) to_loop: Sender<BgMsg>,
    /// How the loop asks for the latest release; none unless a test sets it.
    pub(super) update_check: Option<crate::tui::runtime::update_check::UpdateCheck>,
}

pub(super) fn session(titles: &[&str]) -> Session {
    let client = nudod();
    let inbox = client.inbox().unwrap().id;
    for title in titles {
        add(&client, inbox, title, "");
    }
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Loading);
    app.set_sidebar(false);
    let controls = Controls::default();
    let (answer_write, answer) = mpsc::channel();
    let background = Background::channel();
    let answers = background.sender();
    let mut worker = logged_worker(client.clone(), answers, controls.clone(), answer);
    worker.start(Arc::new(move |_| Ok(Some(inbox))));
    let (live, live_events) = mpsc::channel();
    let Controls { log, fail, stop } = controls;
    Session {
        client,
        inbox,
        app,
        worker,
        log,
        fail,
        answer_write,
        stop,
        live,
        live_events,
        live_started: Rc::default(),
        to_loop: background.sender(),
        background,
        update_check: None,
    }
}

pub(super) fn add(client: &Client, project: ProjectId, title: &str, notes: &str) -> Task {
    let task = NewTask {
        project_id: project,
        title: title.into(),
        notes_md: notes.into(),
        ..Default::default()
    };
    client.add_task(&task).unwrap()
}

/// What a run of the loop left.
pub(super) struct Ran {
    pub(super) result: Result<()>,
    pub(super) io: FakeIo,
    pub(super) log: Log,
    /// The app as the loop left it.
    pub(super) app: App,
}

impl Session {
    /// Runs the loop through `script`, which must make it end.
    pub(super) fn run(self, script: Vec<Step>) -> Ran {
        let Self {
            mut app,
            mut worker,
            log,
            live_events,
            live_started,
            background,
            update_check,
            ..
        } = self;
        let mut io = FakeIo::new(script);
        io.script.push_back(until("the loop to end", |_| false));
        // The stream passes on what the test sends it, from the moment it is opened.
        let start_live = move |tx: Sender<BgMsg>| {
            live_started.set(true);
            std::thread::spawn(move || {
                for event in live_events {
                    if tx.send(event.into()).is_err() {
                        return;
                    }
                }
            });
        };
        let result = event_loop(
            &mut io,
            &mut app,
            &mut worker,
            crate::tui::runtime::event_loop::Startup {
                background,
                start_live,
                theme: crate::theme::load(None, crate::theme::Source::Name("default")).unwrap(),
                terminal: crate::tui::runtime::event_loop::Terminal {
                    detected: crate::tui::shared::theme::Theme::default(),
                    ground: nudo_core::config::Background::Terminal,
                },
                exe_watch: None,
                update_check,
            },
        );
        assert_eq!(io.script.len(), 1, "the loop ended before its script");
        Ran {
            result,
            io,
            log,
            app,
        }
    }
}

/// Whether `below` is drawn on a line after `above`.
pub(super) fn below(screen: &str, below: &str, above: &str) -> bool {
    let line = |text| screen.lines().position(|line| line.contains(text));
    matches!((line(below), line(above)), (Some(b), Some(a)) if b > a)
}

//! `nudo watch`: follows the server's `/events` (through `crate::events`, ADR 0101) and
//! writes one line per event, flushed, so that an agent can react to them without polling.
//!
//! [`Filter`] decides which events count, [`Watcher`] turns what the stream says into
//! lines, warnings or the end, and [`drain`] writes them.

use std::collections::HashSet;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use nudo_core::api::{API_VERSION_COMMENT_EVENTS, Event, EventEnvelope};
use nudo_core::model::{Comment, ProjectId, TaskId, short_id};
use nudo_core::text::escape_line;

use chrono::Local;

use super::Ctx;
use crate::cli::WatchArgs;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::events::{self, Feed, Offline};
use crate::output::Style;

/// How often the wait for the next event looks at whether it was interrupted.
const POLL: Duration = Duration::from_millis(100);

/// What `nudo watch` follows.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Scope {
    /// Every project.
    All,
    /// One project.
    Project(ProjectId),
    /// These tasks and everything under them, in any project.
    Tasks(Vec<TaskId>),
}

impl Scope {
    /// Whether something in `project`, about `task` (a subtask of `parent`, if it is one),
    /// is in scope. A project event has no task. `above` says whether one of the wanted
    /// tasks is over `parent`.
    fn takes(
        &self,
        project: ProjectId,
        task: Option<TaskId>,
        parent: Option<TaskId>,
        above: &Above,
    ) -> bool {
        match self {
            Self::All => true,
            Self::Project(wanted) => *wanted == project,
            Self::Tasks(wanted) => {
                let named = [task, parent].into_iter().flatten();
                named.into_iter().any(|t| wanted.contains(&t))
                    || parent.is_some_and(|parent| above(parent, wanted))
            }
        }
    }
}

/// Whether one of the wanted tasks is over the given one.
type Above<'a> = dyn Fn(TaskId, &[TaskId]) -> bool + 'a;

/// Whether one of `wanted` is over the task `from`, asking `parent_of` for one parent at a
/// time, and not for the same one twice. A task that is not there drops the event; any
/// other failure lets it through, as a lost answer is worse than one notice too many.
fn is_under(
    from: TaskId,
    wanted: &[TaskId],
    parent_of: impl Fn(TaskId) -> Result<Option<TaskId>>,
) -> bool {
    let mut seen = HashSet::from([from]);
    let mut at = from;
    loop {
        match parent_of(at) {
            Ok(Some(parent)) if wanted.contains(&parent) => return true,
            Ok(Some(parent)) if seen.insert(parent) => at = parent,
            Ok(_) => return false,
            Err(err) => return err.code() != "not_found",
        }
    }
}

/// Which events `nudo watch` prints.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Filter {
    scope: Scope,
    /// Only new comments, instead of everything else.
    comments: bool,
    /// Only the comments by one of these, if there is any. Trimmed.
    authors: Vec<String>,
    /// Not the comments by any of these. Trimmed.
    not_authors: Vec<String>,
}

impl Filter {
    fn new(args: &WatchArgs, scope: Scope) -> Self {
        let trimmed = |names: &[String]| names.iter().map(|n| n.trim().to_string()).collect();
        Self {
            scope,
            comments: args.comments,
            authors: trimmed(&args.author),
            not_authors: trimmed(&args.not_author),
        }
    }

    /// [`Filter::admits_with`] when nothing is over any task.
    #[cfg(test)]
    fn admits(&self, event: &Event) -> bool {
        self.admits_with(event, &|_, _| false)
    }

    /// Whether `event` is printed. A `resync` always is: the server says the events missed
    /// something, whatever the scope.
    fn admits_with(&self, event: &Event, above: &Above) -> bool {
        match event {
            Event::Resync => true,
            Event::CommentAdded {
                comment,
                project_id,
                parent_id,
            } => {
                self.comments
                    && self.admits_author(comment)
                    && self
                        .scope
                        .takes(*project_id, Some(comment.task_id), *parent_id, above)
            }
            _ if self.comments => false,
            Event::TaskCreated { task } | Event::TaskUpdated { task } => {
                self.scope
                    .takes(task.project_id, Some(task.id), task.parent_id, above)
            }
            Event::TaskDeleted { id, project_id } => {
                self.scope.takes(*project_id, Some(*id), None, above)
            }
            Event::ProjectUpdated { project } => self.scope.takes(project.id, None, None, above),
            Event::ProjectDeleted { id } => self.scope.takes(*id, None, None, above),
            Event::LabelsChanged { project_id } => self.scope.takes(*project_id, None, None, above),
        }
    }

    fn admits_author(&self, comment: &Comment) -> bool {
        let author = comment.author.trim();
        let listed = |names: &[String]| names.iter().any(|n| n == author);
        (self.authors.is_empty() || listed(&self.authors)) && !listed(&self.not_authors)
    }
}

/// The first line of `body`, with an ellipsis if there is more.
fn first_line(body: &str) -> String {
    let body = body.trim();
    match body.split_once('\n') {
        Some((first, _)) => format!("{}…", first.trim_end()),
        None => body.to_string(),
    }
}

/// The text of an event, in the user's language.
fn describe(event: &Event) -> String {
    match event {
        Event::TaskCreated { task } => {
            fl!(
                "watch-task-created",
                id = short_id(&task.id),
                title = escape_line(&task.title).into_owned()
            )
        }
        Event::TaskUpdated { task } => {
            fl!(
                "watch-task-updated",
                id = short_id(&task.id),
                title = escape_line(&task.title).into_owned()
            )
        }
        Event::TaskDeleted { id, .. } => fl!("watch-task-deleted", id = short_id(id)),
        Event::ProjectUpdated { project } => {
            let name = crate::i18n::project_name(project).into_owned();
            fl!("watch-project-updated", name = name)
        }
        Event::ProjectDeleted { id } => fl!("watch-project-deleted", id = id.to_string()),
        Event::CommentAdded { comment, .. } => fl!(
            "watch-comment",
            id = short_id(&comment.task_id),
            author = escape_line(comment.author.trim()).into_owned(),
            body = escape_line(&first_line(&comment.body_md)).into_owned()
        ),
        Event::LabelsChanged { project_id } => {
            fl!("watch-labels-changed", id = project_id.to_string())
        }
        Event::Resync => fl!("watch-resync"),
    }
}

/// The line of `event` for a terminal: its text in the colour of what happened (a creation is
/// success, a deletion danger, an update or a comment accent, a resync a warning), after the
/// time `at` it arrived, dimmed. With a plain style it is [`describe`]'s text, as it is.
fn describe_styled(event: &Event, at: &str, style: &Style) -> String {
    let text = describe(event);
    if !style.is_colour() {
        return text;
    }
    let text = match event {
        Event::TaskCreated { .. } => style.success(&text),
        Event::TaskDeleted { .. } | Event::ProjectDeleted { .. } => style.danger(&text),
        Event::Resync => style.warning(&text),
        _ => style.accent(&text),
    };
    format!("{} {text}", style.dim(at))
}

/// What to do about one thing the stream said.
#[derive(Debug, PartialEq)]
enum Step {
    /// Nothing.
    Skip,
    /// Write this line to stdout.
    Print(String),
    /// Write this warning to stderr.
    Warn(String),
    /// Write this warning to stderr, and then this line to stdout.
    WarnThenPrint(String, String),
    /// Stop, with this failure.
    Stop(Offline),
}

/// The error `nudo watch` ends with when the connection fails for good.
fn connection_error(offline: &Offline) -> Error {
    let text = offline.describe();
    match offline {
        Offline::Revoked => Error::Refused {
            code: "session_revoked",
            message: text,
        },
        Offline::Unreachable => Error::Unreachable(fl!("watch-err-connect", reason = text)),
        _ => Error::Transport(fl!("watch-err-connect", reason = text)),
    }
}

/// Where the streams of a watch are: whether the next one has a gap before it, which only
/// a server that resumes streams can fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    /// Nothing was open yet, and no cursor was given: no gap.
    Fresh,
    /// Nothing was open yet, and the first stream was asked to start after a cursor
    /// (`--since`), which a server that keeps no log cannot do.
    Since,
    /// A stream was open: the next one follows a gap.
    Running,
}

/// Turns the feeds of the stream into [`Step`]s.
struct Watcher<'a> {
    filter: Filter,
    /// Asks for the parent of a task, to find the subtasks far below the ones named.
    parent_of: Box<dyn Fn(TaskId) -> Result<Option<TaskId>> + 'a>,
    json: bool,
    /// Whether a stream was ever open: a connection after that is a reconnection.
    connected_before: bool,
    /// Whether the next stream has a gap before it.
    start: Start,
    /// Why the connection is down, once the reader has been told.
    offline: Option<Offline>,
    /// Paints the lines of a terminal; a plain one leaves them as they are.
    style: Style,
}

impl<'a> Watcher<'a> {
    fn new(filter: Filter, json: bool) -> Self {
        Self {
            filter,
            parent_of: Box::new(|_| Ok(None)),
            json,
            connected_before: false,
            start: Start::Fresh,
            offline: None,
            style: Style::unpainted(),
        }
    }

    /// Looks up parents with `parent_of`.
    fn climbing(mut self, parent_of: impl Fn(TaskId) -> Result<Option<TaskId>> + 'a) -> Self {
        self.parent_of = Box::new(parent_of);
        self
    }

    /// Whether `event` is one the filter lets through.
    fn wants(&self, event: &Event) -> bool {
        let above = |from, wanted: &[TaskId]| is_under(from, wanted, &self.parent_of);
        self.filter.admits_with(event, &above)
    }

    /// Paints the lines of events with `style`.
    fn styled(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Says that the first stream was asked to start after a cursor.
    fn since(mut self, given: bool) -> Self {
        if given {
            self.start = Start::Since;
        }
        self
    }

    /// The line of `event`: its envelope as compact JSON, or its text.
    fn line(&self, envelope: &EventEnvelope) -> String {
        if self.json {
            serde_json::to_string(envelope).unwrap_or_default()
        } else {
            let at = Local::now().format("%H:%M:%S").to_string();
            describe_styled(&envelope.event, &at, &self.style)
        }
    }

    fn on(&mut self, feed: Feed) -> Step {
        match feed {
            Feed::Unreadable => Step::Skip,
            Feed::Connected => {
                self.offline = None;
                self.connected_before = true;
                Step::Skip
            }
            Feed::Opened { resumed } => self.opened(resumed),
            Feed::Event(envelope) => {
                let envelope = *envelope;
                if self.wants(&envelope.event) {
                    Step::Print(self.line(&envelope))
                } else {
                    Step::Skip
                }
            }
            Feed::Disconnected(offline) => self.disconnected(offline),
        }
    }

    /// A stream is open. If it resumed, what was missed comes down it. If not, what happened
    /// while there was none is lost (also for a stream that only replaced an old one):
    /// tell the reader to look. The first stream has no gap, unless it was asked to start
    /// after a cursor that the server cannot honour.
    fn opened(&mut self, resumed: bool) -> Step {
        let start = std::mem::replace(&mut self.start, Start::Running);
        if resumed || start == Start::Fresh {
            return Step::Skip;
        }
        let resync = self.line(&Event::Resync.into());
        if start == Start::Running || self.json {
            Step::Print(resync)
        } else {
            Step::WarnThenPrint(fl!("watch-since-unsupported"), resync)
        }
    }

    /// Before the first connection, or for good, the end; otherwise the stream comes back,
    /// so a warning, once per reason (the translated text only: `--json` is for scripts,
    /// which see the `resync` line after the reconnection).
    fn disconnected(&mut self, offline: Offline) -> Step {
        if !self.connected_before || offline.is_final() {
            return Step::Stop(offline);
        }
        let warning = fl!("watch-lost", reason = offline.describe());
        let repeated = self.offline.replace(offline.clone()).as_ref() == Some(&offline);
        if repeated || self.json {
            return Step::Skip;
        }
        Step::Warn(warning)
    }
}

/// Writes what `feeds` bring, through `watcher`, until it is told to stop, `interrupted`
/// is set or the reader of stdout goes away. A closed pipe or an interruption is a
/// success; `Err` is what stopped the stream.
fn drain(
    feeds: &Receiver<Feed>,
    watcher: &mut Watcher,
    (out, err): (&mut impl Write, &mut impl Write),
    interrupted: &AtomicBool,
) -> Result<()> {
    while !interrupted.load(Ordering::Relaxed) {
        let feed = match feeds.recv_timeout(POLL) {
            Ok(feed) => feed,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
        let written = match watcher.on(feed) {
            Step::Skip => Ok(()),
            Step::Print(line) => writeln!(out, "{line}").and_then(|()| out.flush()),
            // A warning that cannot be written is not worth stopping for.
            Step::Warn(text) => {
                let _ = writeln!(err, "{text}");
                Ok(())
            }
            Step::WarnThenPrint(text, line) => {
                let _ = writeln!(err, "{text}");
                writeln!(out, "{line}").and_then(|()| out.flush())
            }
            Step::Stop(offline) => return Err(connection_error(&offline)),
        };
        match written {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
            Err(e) => return Err(Error::Io(e.to_string())),
        }
    }
    Ok(())
}

/// A flag that Ctrl-C and `kill` set, instead of ending the process at once: the watch ends
/// with a success. Where there are no such signals it is never set.
fn interrupted_flag() -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        // Best effort: without the handler the signal ends the process as it always does.
        let _ = signal_hook::flag::register(signal, Arc::clone(&flag));
    }
    flag
}

impl Ctx<'_> {
    pub(crate) fn watch(&self, args: &WatchArgs, config: &Config) -> Result<()> {
        if args.comments {
            // An older server would just never send a comment.
            self.client
                .require_api_version(API_VERSION_COMMENT_EVENTS)?;
        } else {
            // Reaches the server first, and starts a local one, so that the stream finds it.
            self.client.health()?;
        }
        let scope = self.watch_scope(args)?;
        let mut watcher = Watcher::new(Filter::new(args, scope), self.json)
            .climbing(|task| Ok(self.client.task(&task.to_string())?.parent_id))
            .since(args.since.is_some())
            .styled(self.style.clone());
        let interrupted = interrupted_flag();
        let (tx, feeds) = mpsc::channel();
        let (server, token, since) = (
            config.server().to_string(),
            config.token().map(String::from),
            args.since.clone(),
        );
        // The thread ends with the process: it may be blocked reading when the watch ends.
        std::thread::spawn(move || {
            events::follow_server(server, token, since, |feed| tx.send(feed).is_ok());
        });
        let (mut out, mut err) = (io::stdout().lock(), io::stderr().lock());
        drain(&feeds, &mut watcher, (&mut out, &mut err), &interrupted)
    }

    /// The tasks named, which win over the project, or else the project asked for, the
    /// current one or every one.
    fn watch_scope(&self, args: &WatchArgs) -> Result<Scope> {
        if !args.task.is_empty() {
            let tasks = args.task.iter().map(|task| self.client.task(task));
            return Ok(Scope::Tasks(
                tasks.map(|t| t.map(|t| t.id)).collect::<Result<_>>()?,
            ));
        }
        if args.all {
            return Ok(Scope::All);
        }
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self
                .current_project()
                .map_err(|e| e.hint_if("no_project", &fl!("cli-hint-no-project-watch")))?,
        };
        Ok(Scope::Project(project.id))
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::{CommentId, Project, ProjectKind, Task};
    use uuid::Uuid;

    use super::*;

    fn project_id() -> ProjectId {
        ProjectId::now_v7()
    }

    fn task_in(project: ProjectId, parent: Option<TaskId>) -> Task {
        let now = Utc::now();
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: project,
            parent_id: parent,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    fn comment_on(task: &Task, author: &str, body: &str) -> Event {
        Event::CommentAdded {
            comment: Comment {
                id: CommentId::now_v7(),
                task_id: task.id,
                body_md: body.into(),
                author: author.into(),
                created_at: task.created_at,
                ..Comment::default()
            },
            project_id: task.project_id,
            parent_id: task.parent_id,
        }
    }

    fn project(id: ProjectId) -> Project {
        let now = Utc::now();
        Project {
            id,
            key: "/tmp/p".into(),
            name: "p".into(),
            kind: ProjectKind::Dir,
            created_at: now,
            updated_at: now,
            archived_at: None,
            stages: Vec::new(),
            role: nudo_core::model::Role::Owner,
            shared: false,
        }
    }

    fn filter(scope: Scope) -> Filter {
        Filter {
            scope,
            comments: false,
            authors: Vec::new(),
            not_authors: Vec::new(),
        }
    }

    fn commenting(scope: Scope) -> Filter {
        Filter {
            comments: true,
            ..filter(scope)
        }
    }

    #[test]
    fn a_project_scope_takes_the_events_of_that_project_only() {
        let (mine, other) = (project_id(), project_id());
        let f = filter(Scope::Project(mine));
        let (here, there) = (task_in(mine, None), task_in(other, None));
        for (event, wanted) in [
            (Event::TaskCreated { task: here.clone() }, true),
            (Event::TaskUpdated { task: here.clone() }, true),
            (
                Event::TaskUpdated {
                    task: there.clone(),
                },
                false,
            ),
            (
                Event::TaskDeleted {
                    id: here.id,
                    project_id: mine,
                },
                true,
            ),
            (
                Event::TaskDeleted {
                    id: there.id,
                    project_id: other,
                },
                false,
            ),
            (
                Event::ProjectUpdated {
                    project: project(mine),
                },
                true,
            ),
            (
                Event::ProjectUpdated {
                    project: project(other),
                },
                false,
            ),
            (Event::ProjectDeleted { id: mine }, true),
            (Event::ProjectDeleted { id: other }, false),
            (Event::Resync, true),
        ] {
            assert_eq!(f.admits(&event), wanted, "{event:?}");
        }
    }

    #[test]
    fn every_project_is_in_the_all_scope() {
        let f = filter(Scope::All);
        assert!(f.admits(&Event::TaskUpdated {
            task: task_in(project_id(), None)
        }));
        assert!(f.admits(&Event::ProjectDeleted { id: project_id() }));
    }

    #[test]
    fn comments_are_only_what_the_comments_flag_asks_for() {
        let mine = project_id();
        let task = task_in(mine, None);
        let comment = comment_on(&task, "someone", "hi");
        let updated = Event::TaskUpdated { task: task.clone() };
        assert!(!filter(Scope::All).admits(&comment));
        assert!(filter(Scope::All).admits(&updated));
        assert!(commenting(Scope::All).admits(&comment));
        assert!(!commenting(Scope::All).admits(&updated));
        // A resync is for everyone.
        assert!(commenting(Scope::All).admits(&Event::Resync));
        let other = comment_on(&task_in(project_id(), None), "someone", "hi");
        assert!(commenting(Scope::Project(mine)).admits(&comment));
        assert!(!commenting(Scope::Project(mine)).admits(&other));
    }

    #[test]
    fn a_task_scope_takes_the_task_and_its_subtasks_whatever_the_project() {
        let task = task_in(project_id(), None);
        let subtask = task_in(task.project_id, Some(task.id));
        let unrelated = task_in(task.project_id, None);
        let moved = task_in(project_id(), None);
        let f = commenting(Scope::Tasks(vec![task.id, moved.id]));
        for (about, wanted) in [
            (&task, true),
            (&subtask, true),
            (&unrelated, false),
            (&moved, true),
        ] {
            assert_eq!(
                f.admits(&comment_on(about, "x", "y")),
                wanted,
                "{}",
                about.id
            );
        }
        let all = filter(Scope::Tasks(vec![task.id]));
        assert!(all.admits(&Event::TaskUpdated {
            task: subtask.clone()
        }));
        assert!(!all.admits(&Event::TaskUpdated { task: unrelated }));
        // A deleted task is known by its id alone.
        let deleted = |id| Event::TaskDeleted {
            id,
            project_id: task.project_id,
        };
        assert!(all.admits(&deleted(task.id)));
        assert!(!all.admits(&deleted(subtask.id)));
        // A project is not a task.
        assert!(!all.admits(&Event::ProjectDeleted {
            id: task.project_id
        }));
    }

    #[test]
    fn a_task_scope_takes_what_is_far_below_a_task_it_names() {
        let ids: Vec<TaskId> = (0..5).map(|_| TaskId::now_v7()).collect();
        let project = project_id();
        let deep = task_in(project, Some(ids[4]));
        let filter = commenting(Scope::Tasks(vec![ids[0]]));
        let asked = std::cell::RefCell::new(Vec::new());
        let above = |from, wanted: &[TaskId]| {
            is_under(from, wanted, |id| {
                asked.borrow_mut().push(id);
                let at = ids.iter().position(|other| *other == id).unwrap();
                Ok(at.checked_sub(1).map(|up| ids[up]))
            })
        };
        assert!(filter.admits_with(&comment_on(&deep, "x", "y"), &above));
        assert_eq!(*asked.borrow(), [ids[4], ids[3], ids[2], ids[1]]);

        // Nothing is asked when the task or its parent is named.
        asked.borrow_mut().clear();
        let child = task_in(project, Some(ids[0]));
        assert!(filter.admits_with(&comment_on(&child, "x", "y"), &above));
        assert!(asked.borrow().is_empty());
    }

    #[test]
    fn a_climb_ends_at_the_top_in_a_cycle_and_on_a_missing_task() {
        let [from, other, wanted] = [TaskId::now_v7(), TaskId::now_v7(), TaskId::now_v7()];
        assert!(!is_under(from, &[wanted], |_| Ok(None)));
        let round = |id| Ok(Some(if id == from { other } else { from }));
        assert!(!is_under(from, &[wanted], round));
        let failing = |code: &str| {
            let code = code.to_string();
            move |_| {
                Err(Error::Api {
                    code: code.clone(),
                    message: String::new(),
                    subject: None,
                    reason: None,
                })
            }
        };
        assert!(!is_under(from, &[wanted], failing("not_found")));
        assert!(is_under(from, &[wanted], failing("internal")));
    }

    #[test]
    fn a_watcher_climbs_to_admit_an_event() {
        let top = TaskId::now_v7();
        let parent = TaskId::now_v7();
        let deep = task_in(project_id(), Some(parent));
        let watcher = Watcher::new(filter(Scope::Tasks(vec![top])), false);
        let event = Event::TaskUpdated { task: deep };
        assert!(!watcher.wants(&event));
        assert!(watcher.climbing(move |_| Ok(Some(top))).wants(&event));
    }

    fn authored(authors: &[&str], not_authors: &[&str]) -> Filter {
        let names = |n: &[&str]| n.iter().map(ToString::to_string).collect();
        Filter {
            authors: names(authors),
            not_authors: names(not_authors),
            ..commenting(Scope::All)
        }
    }

    #[test]
    fn authors_match_exactly_after_trimming() {
        let task = task_in(project_id(), None);
        let by = |author: &str| comment_on(&task, author, "x");
        let f = authored(&["Opus 5.5"], &[]);
        assert!(f.admits(&by("Opus 5.5")));
        assert!(f.admits(&by("  Opus 5.5 ")));
        assert!(!f.admits(&by("Opus")));
        assert!(!f.admits(&by("opus 5.5")));
        assert!(!f.admits(&by("")));
        let not = authored(&[], &["Opus 5.5"]);
        assert!(!not.admits(&by("Opus 5.5")));
        assert!(not.admits(&by("Sonnet")));
        assert!(not.admits(&by("")));
    }

    #[test]
    fn the_empty_author_is_an_author() {
        let task = task_in(project_id(), None);
        let by = |author: &str| comment_on(&task, author, "x");
        let only_nameless = authored(&[""], &[]);
        assert!(only_nameless.admits(&by("")));
        assert!(only_nameless.admits(&by("  ")));
        assert!(!only_nameless.admits(&by("someone")));
        let named = authored(&[], &[""]);
        assert!(!named.admits(&by("")));
        assert!(named.admits(&by("someone")));
        // Both: listed and not skipped.
        let both = authored(&["a", "b"], &["b"]);
        assert!(both.admits(&by("a")));
        assert!(!both.admits(&by("b")));
        assert!(!both.admits(&by("c")));
    }

    #[test]
    fn the_filter_trims_the_names_it_is_given() {
        let args = WatchArgs {
            comments: true,
            project: None,
            all: true,
            task: Vec::new(),
            author: vec![" a ".into(), String::new()],
            not_author: vec!["b\n".into()],
            since: None,
        };
        let f = Filter::new(&args, Scope::All);
        assert_eq!(f.authors, ["a", ""]);
        assert_eq!(f.not_authors, ["b"]);
        assert!(f.comments);
    }

    #[test]
    fn a_comment_shows_its_first_line_and_an_ellipsis_if_it_goes_on() {
        assert_eq!(first_line("one line"), "one line");
        assert_eq!(first_line("  padded \n"), "padded");
        assert_eq!(first_line("first  \nsecond"), "first…");
        assert_eq!(first_line("first\n\n\nlast"), "first…");
        assert_eq!(first_line(""), "");
    }

    #[test]
    fn a_terminal_gets_each_event_in_its_colour_after_its_time() {
        let style = Style::themed(crate::theme::default_styles(false), false);
        let mut task = task_in(project_id(), None);
        task.title = "write docs".into();
        let events = [
            Event::TaskCreated { task: task.clone() },
            Event::TaskUpdated { task: task.clone() },
            Event::TaskDeleted {
                id: task.id,
                project_id: task.project_id,
            },
            comment_on(&task, "ana", "looks good"),
            Event::Resync,
        ];
        let lines: Vec<String> = events
            .iter()
            .map(|event| describe_styled(event, "09:30:00", &style).replace('\x1b', "␛"))
            .collect();
        let lines = lines.join("\n").replace(&short_id(&task.id), "ID");
        insta::assert_snapshot!(lines);
    }

    #[test]
    fn without_a_terminal_an_event_is_its_text_alone() {
        let event = Event::Resync;
        assert_eq!(
            describe_styled(&event, "09:30:00", &Style::plain()),
            describe(&event)
        );
    }

    fn watcher(json: bool) -> Watcher<'static> {
        Watcher::new(commenting(Scope::All), json)
    }

    fn envelope(event: Event) -> Box<EventEnvelope> {
        Box::new(EventEnvelope {
            event,
            session_id: Some(Uuid::now_v7()),
            cursor: None,
        })
    }

    #[test]
    fn a_comment_is_a_line_with_its_task_its_author_and_its_first_line() {
        let task = task_in(project_id(), None);
        let event = comment_on(&task, " Opus 5.5 ", "Found it.\nMore below.");
        let Step::Print(line) = watcher(false).on(Feed::Event(envelope(event))) else {
            panic!("a line");
        };
        let id = short_id(&task.id);
        assert!(line.contains(&id), "{line}");
        assert!(line.contains("Opus 5.5"), "{line}");
        assert!(line.ends_with("Found it.…"), "{line}");
        assert!(!line.contains('\n'), "{line}");
    }

    #[test]
    fn control_characters_in_the_text_are_escaped_and_never_split_a_line() {
        let mut task = task_in(project_id(), None);
        task.title = "a\nb\x1b[31m\rc".into();
        let created = Event::TaskCreated { task: task.clone() };
        let mut every = Watcher::new(filter(Scope::All), false);
        let Step::Print(line) = every.on(Feed::Event(envelope(created))) else {
            panic!("a line");
        };
        assert!(!line.contains(['\n', '\r', '\x1b']), "{line:?}");
        assert!(line.contains("\\u{1b}"), "{line:?}");
        let comment = comment_on(&task, "me\x1b[2J", "first\rline\x07\nsecond");
        let Step::Print(line) = watcher(false).on(Feed::Event(envelope(comment))) else {
            panic!("a line");
        };
        assert!(!line.contains(['\n', '\r', '\x1b', '\x07']), "{line:?}");
        assert!(line.ends_with('…'), "{line:?}");
    }

    #[test]
    fn json_is_the_compact_envelope_on_one_line() {
        let task = task_in(project_id(), None);
        let sent = envelope(comment_on(&task, "me", "a\nb"));
        let Step::Print(line) = watcher(true).on(Feed::Event(sent.clone())) else {
            panic!("a line");
        };
        assert!(!line.contains('\n'), "{line}");
        assert_eq!(serde_json::from_str::<EventEnvelope>(&line).unwrap(), *sent);
    }

    #[test]
    fn every_kind_of_event_has_a_line_of_its_own() {
        let id = project_id();
        let task = task_in(id, None);
        let lines: std::collections::HashSet<_> = [
            Event::TaskCreated { task: task.clone() },
            Event::TaskUpdated { task: task.clone() },
            Event::TaskDeleted {
                id: task.id,
                project_id: id,
            },
            Event::ProjectUpdated {
                project: project(id),
            },
            Event::ProjectDeleted { id },
            comment_on(&task, "me", "hi"),
            Event::Resync,
        ]
        .iter()
        .map(describe)
        .collect();
        assert_eq!(lines.len(), 7, "{lines:?}");
    }

    #[test]
    fn what_the_filter_refuses_and_what_is_not_an_event_prints_nothing() {
        let mut w = watcher(false);
        let updated = Event::TaskUpdated {
            task: task_in(project_id(), None),
        };
        assert_eq!(w.on(Feed::Event(envelope(updated))), Step::Skip);
        assert_eq!(w.on(Feed::Opened { resumed: false }), Step::Skip);
        assert_eq!(w.on(Feed::Unreadable), Step::Skip);
    }

    const NEW: Feed = Feed::Opened { resumed: false };
    const RESUMED: Feed = Feed::Opened { resumed: true };

    #[test]
    fn the_first_stream_is_quiet_and_the_next_ones_that_did_not_resume_say_resync() {
        let resync = Step::Print(describe(&Event::Resync));
        let mut w = watcher(false);
        assert_eq!(w.on(Feed::Connected), Step::Skip);
        assert_eq!(w.on(NEW), Step::Skip);
        assert!(matches!(
            w.on(Feed::Disconnected(Offline::Dropped)),
            Step::Warn(_)
        ));
        assert_eq!(w.on(Feed::Connected), Step::Skip);
        assert_eq!(w.on(NEW), resync);
        // A renewal has no `Connected`, and says it just the same.
        assert_eq!(w.on(NEW), resync);
        // As JSON, the envelope of a resync.
        let mut json = watcher(true);
        json.on(Feed::Connected);
        json.on(NEW);
        json.on(Feed::Disconnected(Offline::Dropped));
        json.on(Feed::Connected);
        assert_eq!(json.on(NEW), Step::Print(r#"{"type":"resync"}"#.into()));
    }

    #[test]
    fn a_stream_that_resumed_says_nothing() {
        let mut w = watcher(false);
        w.on(Feed::Connected);
        w.on(NEW);
        w.on(Feed::Disconnected(Offline::Dropped));
        w.on(Feed::Connected);
        assert_eq!(w.on(RESUMED), Step::Skip);
        assert_eq!(w.on(RESUMED), Step::Skip);
    }

    #[test]
    fn since_is_quiet_when_resumed_and_warns_when_the_server_cannot() {
        let mut w = watcher(false).since(true);
        w.on(Feed::Connected);
        assert_eq!(w.on(RESUMED), Step::Skip);
        let mut old = watcher(false).since(true);
        old.on(Feed::Connected);
        assert_eq!(
            old.on(NEW),
            Step::WarnThenPrint(fl!("watch-since-unsupported"), describe(&Event::Resync))
        );
        // Once: the next streams are plain reconnections.
        assert_eq!(old.on(NEW), Step::Print(describe(&Event::Resync)));
        // As JSON there is no warning.
        let mut json = watcher(true).since(true);
        json.on(Feed::Connected);
        assert_eq!(json.on(NEW), Step::Print(r#"{"type":"resync"}"#.into()));
    }

    #[test]
    fn json_lines_carry_the_cursor_of_their_event() {
        let task = task_in(project_id(), None);
        let mut sent = envelope(comment_on(&task, "me", "x"));
        sent.cursor = Some("12.ab".into());
        let Step::Print(line) = watcher(true).on(Feed::Event(sent)) else {
            panic!("a line");
        };
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["cursor"], "12.ab");
    }

    #[test]
    fn a_reason_is_warned_of_once_until_it_changes_or_the_stream_is_back() {
        let mut w = watcher(false);
        w.on(Feed::Connected);
        let down = |w: &mut Watcher, reason| w.on(Feed::Disconnected(reason));
        assert!(matches!(down(&mut w, Offline::Dropped), Step::Warn(_)));
        assert_eq!(down(&mut w, Offline::Dropped), Step::Skip);
        assert!(matches!(down(&mut w, Offline::Unreachable), Step::Warn(_)));
        assert_eq!(down(&mut w, Offline::Unreachable), Step::Skip);
        let bad = || Offline::Transport("bad certificate".into());
        assert!(matches!(down(&mut w, bad()), Step::Warn(_)));
        assert_eq!(down(&mut w, bad()), Step::Skip);
        // A later refusal of the token is retried, not the end.
        assert!(matches!(down(&mut w, Offline::Unauthorized), Step::Warn(_)));
        w.on(Feed::Connected);
        assert!(matches!(down(&mut w, Offline::Unreachable), Step::Warn(_)));
    }

    #[test]
    fn json_has_no_warnings() {
        let mut w = watcher(true);
        w.on(Feed::Connected);
        assert_eq!(w.on(Feed::Disconnected(Offline::Dropped)), Step::Skip);
    }

    #[test]
    fn a_failure_to_connect_at_first_or_a_revoked_session_stops_it() {
        for offline in [
            Offline::Unreachable,
            Offline::Unauthorized,
            Offline::Status(502),
        ] {
            assert_eq!(
                watcher(false).on(Feed::Disconnected(offline.clone())),
                Step::Stop(offline)
            );
        }
        let mut w = watcher(false);
        w.on(Feed::Connected);
        assert_eq!(
            w.on(Feed::Disconnected(Offline::Revoked)),
            Step::Stop(Offline::Revoked)
        );
    }

    #[test]
    fn the_failures_are_errors_with_their_own_code() {
        let error = |o: Offline| connection_error(&o);
        assert_eq!(error(Offline::Revoked).code(), "session_revoked");
        assert_eq!(error(Offline::Unreachable).code(), "transport");
        assert_eq!(error(Offline::Status(502)).code(), "transport");
        let transport = error(Offline::Transport("bad certificate".into()));
        assert_eq!(transport.code(), "transport");
        assert!(transport.to_string().contains("bad certificate"));
        assert_eq!(error(Offline::Unreachable).exit_code(), 1);
        assert!(error(Offline::Status(502)).to_string().contains("502"));
    }

    /// What `drain` wrote, and how it ended.
    fn drained(feeds: Vec<Feed>, json: bool) -> (Result<()>, String, String) {
        let (tx, rx) = mpsc::channel();
        for feed in feeds {
            tx.send(feed).unwrap();
        }
        drop(tx);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let done = drain(
            &rx,
            &mut watcher(json),
            (&mut out, &mut err),
            &AtomicBool::new(false),
        );
        (
            done,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn drain_writes_a_line_per_event_and_a_warning_per_loss() {
        let task = task_in(project_id(), None);
        let comment = |body| Feed::Event(envelope(comment_on(&task, "me", body)));
        let (done, out, err) = drained(
            vec![
                Feed::Connected,
                NEW,
                comment("one"),
                Feed::Disconnected(Offline::Dropped),
                Feed::Connected,
                NEW,
                comment("two"),
            ],
            false,
        );
        assert!(done.is_ok());
        let lines: Vec<_> = out.lines().collect();
        assert_eq!(lines.len(), 3, "{out}");
        assert!(lines[0].ends_with("one"), "{out}");
        assert_eq!(lines[1], describe(&Event::Resync));
        assert!(lines[2].ends_with("two"), "{out}");
        assert_eq!(err.lines().count(), 1, "{err}");
    }

    #[test]
    fn drain_fails_when_the_first_connection_does() {
        let (done, out, _) = drained(vec![Feed::Disconnected(Offline::Unreachable)], false);
        assert_eq!(done.unwrap_err().code(), "transport");
        assert_eq!(out, "");
    }

    #[test]
    fn drain_stops_quietly_when_interrupted_or_the_stream_is_gone() {
        let (_tx, rx) = mpsc::channel::<Feed>();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let stop = AtomicBool::new(true);
        assert!(drain(&rx, &mut watcher(false), (&mut out, &mut err), &stop).is_ok());
        assert_eq!(out, Vec::<u8>::new());
        assert!(drained(Vec::new(), false).0.is_ok());
    }

    /// A writer whose reader went away.
    struct Closed(io::ErrorKind);

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_closed_pipe_ends_it_with_success_and_any_other_write_error_does_not() {
        let task = task_in(project_id(), None);
        for (kind, ok) in [
            (io::ErrorKind::BrokenPipe, true),
            (io::ErrorKind::PermissionDenied, false),
        ] {
            let (tx, rx) = mpsc::channel();
            tx.send(Feed::Event(envelope(comment_on(&task, "me", "x"))))
                .unwrap();
            let mut err = Vec::new();
            let done = drain(
                &rx,
                &mut watcher(false),
                (&mut Closed(kind), &mut err),
                &AtomicBool::new(false),
            );
            assert_eq!(done.is_ok(), ok, "{kind:?}");
        }
    }
}

//! TUI state and key handling. No terminal or network here: keys turn into state
//! changes and [`Command`]s, which `tui::run` carries out against the server.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use chrono::{Days, Local, NaiveDate};
use nudo_core::api::Anchor;
use nudo_core::model::{
    MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS, ProjectKind, ProjectPath, ProjectSummary, Task,
    TaskCount,
};
use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::{Position, Rect};
use uuid::Uuid;

use super::dates;
use super::job::Search;
use super::keymap::{self, Action};
use super::live::{ChangeKind, Offline, TaskChange};
use super::select::{DetailText, Point, Selection};
use super::theme::Theme;
use super::ui;
use super::undo::{self, Undo};

/// Stand-ins for the state set outside key handling, for the tests to reach it.
#[cfg(test)]
mod testing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// Overdue and due today, every project.
    Today,
    /// Due after today, every project, grouped by date.
    Upcoming,
    /// Every project.
    All,
    Project(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionKey {
    Overdue,
    Today,
    Upcoming,
    Date(NaiveDate),
    NoDate,
    /// Completed yesterday.
    Yesterday,
    /// Completed before yesterday.
    Completed,
    /// The completed results of a search. Folded on its own, so that folding Completed
    /// cannot hide what a search found.
    CompletedResults,
}

/// `c` steps through them in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletedFilter {
    /// Today's (at the end of the Today section) and yesterday's (in their own section).
    Recent,
    /// Also the older ones, in a Completed section loaded a page at a time.
    All,
    Hidden,
    /// Only today's.
    Today,
}

impl CompletedFilter {
    fn next(self) -> Self {
        match self {
            CompletedFilter::Recent => CompletedFilter::All,
            CompletedFilter::All => CompletedFilter::Hidden,
            CompletedFilter::Hidden => CompletedFilter::Today,
            CompletedFilter::Today => CompletedFilter::Recent,
        }
    }

    pub fn label(self) -> String {
        match self {
            CompletedFilter::Recent => fl!("tui-done-recent"),
            CompletedFilter::All => fl!("tui-done-all"),
            CompletedFilter::Hidden => fl!("tui-done-none"),
            CompletedFilter::Today => fl!("tui-done-today"),
        }
    }
}

/// Older completed tasks loaded per page of the Completed section.
pub const DONE_PAGE: u64 = 100;
/// The next page loads when the selection gets this close to the end of the list.
const LOAD_AHEAD: usize = 10;
/// How long typing has to stop before a search goes to the server.
pub const SEARCH_DEBOUNCE: Duration = Duration::from_millis(200);
/// How long `J`/`K` wait for the next press before the new place of the task is saved.
pub const REORDER_DEBOUNCE: Duration = Duration::from_millis(500);
/// How long a footer message stays before the key hints come back; errors stay longer.
const MESSAGE_TIME: Duration = Duration::from_secs(3);
const ERROR_TIME: Duration = Duration::from_secs(6);
/// How long a task changed elsewhere stands out.
const HIGHLIGHT_FOR: Duration = Duration::from_secs(5);
/// How long the events of a write made here are taken as its own.
const OWN_WRITE_FOR: Duration = Duration::from_secs(5);
/// How long a write can take before the footer explains why keys wait.
const SLOW_WRITE: Duration = Duration::from_secs(1);
/// Two clicks on the same row this close together are a double click; terminals do
/// not report the system's setting.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// Changes outside the list, counted per project in the order they came, for one line
/// in the footer. It starts over once the footer shows something else.
#[derive(Default)]
struct OffscreenChanges {
    /// Project, tasks created there, tasks changed or deleted there.
    counts: Vec<(Uuid, usize, usize)>,
    /// The footer message these counts were last written as.
    shown: Option<Instant>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Section {
        key: SectionKey,
        title: String,
        count: usize,
        /// Tasks of the section still on the server (older completed ones).
        more: u64,
        collapsed: bool,
    },
    Task {
        id: Uuid,
        depth: u8,
    },
}

impl Row {
    /// Whether two rows stand for the same task or section, whatever their counts.
    fn same(&self, other: &Row) -> bool {
        match (self, other) {
            (Row::Task { id: a, .. }, Row::Task { id: b, .. }) => a == b,
            (Row::Section { key: a, .. }, Row::Section { key: b, .. }) => a == b,
            _ => false,
        }
    }

    fn id(&self) -> RowId {
        match self {
            Row::Task { id, .. } => RowId::Task(*id),
            Row::Section { key, .. } => RowId::Section(*key),
        }
    }
}

/// What identifies a row across rebuilds of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowId {
    Task(Uuid),
    Section(SectionKey),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
    Add {
        project: Option<Uuid>,
        parent: Option<Uuid>,
        due_today: bool,
    },
    Title(Uuid),
    Due(Uuid),
    /// The notes of a task: the only input that spans several lines.
    Notes(Uuid),
    /// The name of a project.
    ProjectName(Uuid),
    Search,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub kind: InputKind,
    pub text: String,
    /// The text it opened with.
    initial: String,
    /// Cursor position in characters.
    pub cursor: usize,
}

impl Input {
    fn new(kind: InputKind, text: &str) -> Self {
        Input {
            kind,
            text: text.to_string(),
            initial: text.to_string(),
            cursor: text.chars().count(),
        }
    }

    /// Empties the text for the next subtask, once the one typed is saved.
    fn clear(&mut self) {
        self.text.clear();
        self.initial.clear();
        self.cursor = 0;
    }

    /// The prompt and, for some inputs, an explanation that goes in parentheses after it.
    pub fn prompt(&self) -> (String, Option<String>) {
        match self.kind {
            InputKind::Add {
                parent: Some(_), ..
            } => (
                fl!("tui-prompt-add-subtask"),
                Some(fl!("tui-prompt-add-subtask-hint")),
            ),
            InputKind::Add { .. } => (fl!("tui-prompt-add"), Some(fl!("tui-prompt-add-hint"))),
            InputKind::Title(_) => (fl!("tui-prompt-title"), None),
            InputKind::Due(_) => (fl!("tui-prompt-due"), Some(fl!("tui-prompt-due-hint"))),
            InputKind::Notes(_) => (fl!("tui-prompt-notes"), Some(fl!("tui-prompt-notes-hint"))),
            InputKind::ProjectName(_) => (fl!("tui-prompt-project-name"), None),
            InputKind::Search => (fl!("tui-prompt-search"), None),
        }
    }

    /// Whether the text may hold line breaks.
    fn multiline(&self) -> bool {
        matches!(self.kind, InputKind::Notes(_))
    }

    /// Whether `key` adds a line. Shift only arrives on terminals that report it.
    fn is_new_line(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter
            && self.multiline()
            && key
                .modifiers
                .intersects(KeyModifiers::SHIFT | KeyModifiers::ALT)
    }

    /// Whether Enter only closes the input: an empty add, title or project name sends nothing.
    fn enter_is_noop(&self) -> bool {
        matches!(
            self.kind,
            InputKind::Add { .. } | InputKind::Title(_) | InputKind::ProjectName(_)
        ) && self.text.trim().is_empty()
    }

    /// Inserts `text` at the cursor.
    fn insert(&mut self, text: &str) {
        let at = self.byte_at(self.cursor);
        self.text.insert_str(at, text);
        self.cursor += text.chars().count();
    }

    /// Cursor positions (in characters) where the cursor's line starts and ends.
    fn line_bounds(&self) -> (usize, usize) {
        let chars: Vec<char> = self.text.chars().collect();
        let start = chars[..self.cursor]
            .iter()
            .rposition(|&c| c == '\n')
            .map_or(0, |i| i + 1);
        let end = chars[self.cursor..]
            .iter()
            .position(|&c| c == '\n')
            .map_or(chars.len(), |i| self.cursor + i);
        (start, end)
    }

    /// Moves the cursor to the previous or next line, keeping its column when the line
    /// is long enough and going to the end of it otherwise.
    fn move_line(&mut self, down: bool) {
        let (start, end) = self.line_bounds();
        let column = self.cursor - start;
        let chars: Vec<char> = self.text.chars().collect();
        let (target_start, target_end) = if down {
            if end >= chars.len() {
                return;
            }
            let next = end + 1;
            let next_end = chars[next..]
                .iter()
                .position(|&c| c == '\n')
                .map_or(chars.len(), |i| next + i);
            (next, next_end)
        } else {
            if start == 0 {
                return;
            }
            let prev_start = chars[..start - 1]
                .iter()
                .rposition(|&c| c == '\n')
                .map_or(0, |i| i + 1);
            (prev_start, start - 1)
        };
        self.cursor = (target_start + column).min(target_end);
    }

    /// The part of the text that counts towards the title limit. The add input leaves
    /// out a trailing `@date` word, which `split_due` turns into the due date, and the
    /// spaces before it, so that a date can still follow a title at the limit. A lone
    /// trailing `@` is left out too, as it is how such a date starts being typed. Every
    /// other input counts all of it.
    fn counted_title(&self) -> &str {
        match self.kind {
            InputKind::Add { .. } => {
                let end = at_word_start(&self.text).unwrap_or(self.text.len());
                self.text[..end].trim_end()
            }
            _ => &self.text,
        }
    }

    /// The title Enter sends, untrimmed: as `counted_title`, but a lone trailing `@`
    /// stays in it, as `split_due` keeps it.
    fn sent_title(&self) -> &str {
        match (&self.kind, due_suffix_start(&self.text)) {
            (InputKind::Add { .. }, Some(start)) => &self.text[..start],
            _ => &self.text,
        }
    }

    /// The most characters this input's text may have, if it has a limit: a task title
    /// (add or title edit) has `MAX_TITLE_CHARS`, a project name `MAX_PROJECT_NAME_CHARS`.
    pub fn char_limit(&self) -> Option<usize> {
        match self.kind {
            InputKind::Add { .. } | InputKind::Title(_) => Some(MAX_TITLE_CHARS),
            InputKind::ProjectName(_) => Some(MAX_PROJECT_NAME_CHARS),
            _ => None,
        }
    }

    /// Title characters typed so far, if this input has a limit (`char_limit`). In the
    /// add input a trailing `@date` does not count.
    pub fn title_chars(&self) -> Option<usize> {
        self.char_limit()
            .map(|_| self.counted_title().chars().count())
    }

    /// Inserts at the cursor as much of `text` as the title limit allows: the longest
    /// start of it that keeps the title within the limit, or at least no longer than it
    /// was, so an older title over the limit can still be edited down. Where it goes
    /// matters, since chars typed into a trailing `@date` do not count. Only titles and
    /// project names have a limit (`char_limit`); other inputs take everything.
    fn insert_within_limit(&mut self, text: &str) {
        let (Some(limit), Some(before)) = (self.char_limit(), self.title_chars()) else {
            self.insert(text);
            return;
        };
        let at = self.byte_at(self.cursor);
        // Nothing typed into a title gets near this, and it keeps the scan short.
        let chars: Vec<char> = text.chars().take(2 * limit).collect();
        let original = std::mem::take(&mut self.text);
        let mut fits = 0;
        for n in (1..=chars.len()).rev() {
            let inserted: String = chars[..n].iter().collect();
            self.text = format!("{}{inserted}{}", &original[..at], &original[at..]);
            let after = self.title_chars().unwrap_or(0);
            if after <= limit || after <= before {
                fits = n;
                break;
            }
        }
        self.text = original;
        let inserted: String = chars[..fits].iter().collect();
        self.insert(&inserted);
    }

    /// Inserts pasted text at the cursor, on one line and cut to the room left. Runs
    /// of whitespace become one space, which keeps a word pasted between two others
    /// apart from them; only line breaks at the ends go, as copying a line adds them.
    fn paste(&mut self, text: &str) {
        if self.multiline() {
            // Notes keep what was pasted, line breaks included.
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            self.insert(&text);
            return;
        }
        let mut line = String::new();
        for c in text.trim_matches(['\r', '\n']).chars() {
            if !c.is_whitespace() {
                line.push(c);
            } else if !line.ends_with(' ') {
                line.push(' ');
            }
        }
        self.insert_within_limit(&line);
    }

    /// Whether the server would reject this title for its length, which typing cannot
    /// reach: only an older title edited down can still be over. The title it opened
    /// with may predate the limit, so that one passes. In the add input a trailing
    /// `@date` is not part of the title.
    pub fn title_over_limit(&self) -> bool {
        let text = self.sent_title().trim();
        self.char_limit()
            .is_some_and(|limit| text.chars().count() > limit)
            && text != self.initial
    }

    /// Byte offset of the cursor.
    fn byte_at(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(i, _)| i)
    }

    /// Basic line editing, with the usual readline bindings: Ctrl-A start,
    /// Ctrl-E end, Ctrl-U clear, Ctrl-K delete to the end and Ctrl-W delete
    /// the word before the cursor. Other Ctrl or Alt chars are ignored.
    /// Returns false for keys it does not handle.
    fn edit(&mut self, key: KeyEvent) -> bool {
        let len = self.text.chars().count();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            // AltGr arrives as Ctrl+Alt on Windows and types a char, so only
            // Ctrl or Alt alone makes a command.
            KeyCode::Char(c) if ctrl && !alt => match c {
                'a' => self.cursor = self.line_bounds().0,
                'e' => self.cursor = self.line_bounds().1,
                'u' => {
                    let (start, end) = self.line_bounds();
                    let range = self.byte_at(start)..self.byte_at(end);
                    self.text.replace_range(range, "");
                    self.cursor = start;
                }
                'k' => {
                    let range = self.byte_at(self.cursor)..self.byte_at(self.line_bounds().1);
                    self.text.replace_range(range, "");
                }
                'j' if self.multiline() => self.insert("\n"),
                'w' => self.delete_word_before_cursor(),
                _ => {}
            },
            KeyCode::Char(_) if alt && !ctrl => {}
            KeyCode::Char(c) => self.insert_within_limit(c.encode_utf8(&mut [0; 4])),
            KeyCode::Backspace if self.cursor > 0 => {
                let at = self.byte_at(self.cursor - 1);
                self.text.remove(at);
                self.cursor -= 1;
            }
            KeyCode::Delete if self.cursor < len => {
                let at = self.byte_at(self.cursor);
                self.text.remove(at);
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(len),
            KeyCode::Home => self.cursor = self.line_bounds().0,
            KeyCode::End => self.cursor = self.line_bounds().1,
            KeyCode::Up | KeyCode::Down if self.multiline() => {
                self.move_line(key.code == KeyCode::Down)
            }
            KeyCode::Backspace | KeyCode::Delete => {}
            _ => return false,
        }
        true
    }

    /// Deletes the whitespace before the cursor, then the word before that.
    fn delete_word_before_cursor(&mut self) {
        let before: Vec<char> = self.text.chars().take(self.cursor).collect();
        let mut start = self.cursor;
        while start > 0 && before[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !before[start - 1].is_whitespace() {
            start -= 1;
        }
        let range = self.byte_at(start)..self.byte_at(self.cursor);
        self.text.replace_range(range, "");
        self.cursor = start;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Normal,
    Input(Input),
    /// Asking about a project with tasks, counted on the server.
    ConfirmDeleteProject {
        id: Uuid,
        name: String,
        open: u64,
        completed: u64,
    },
    /// Asking before deleting a task, with its subtasks counted on the server.
    ConfirmDeleteTask {
        id: Uuid,
        title: String,
        open: u64,
        completed: u64,
    },
    Help,
    /// Choosing a project by typing part of its name.
    Pick(Picker),
}

/// What choosing a project in the picker does.
#[derive(Debug, Clone, PartialEq)]
pub enum Purpose {
    /// Move the task to the project.
    Move { id: Uuid, title: String },
    /// Open the project as the view.
    Goto,
}

/// The popup that chooses a project: `targets` are all the candidates in sidebar order
/// and `query` narrows them down.
#[derive(Debug, Clone, PartialEq)]
pub struct Picker {
    pub purpose: Purpose,
    pub targets: Vec<Uuid>,
    pub query: String,
    pub selected: usize,
}

impl Picker {
    /// The candidates that match the query, best first; ties keep sidebar order.
    pub fn matches(&self, app: &App) -> Vec<Uuid> {
        let mut ranked: Vec<(usize, Uuid)> = self
            .targets
            .iter()
            .filter_map(|id| Some((rank(&app.project_name(*id), &self.query)?, *id)))
            .collect();
        ranked.sort_by_key(|(score, _)| *score);
        ranked.into_iter().map(|(_, id)| id).collect()
    }
}

/// How well `query` matches `name`, ignoring case and accents: `None` unless the query
/// is a subsequence of the name, 0 when the match starts at the start of a word, and
/// otherwise one more than where it starts.
fn rank(name: &str, query: &str) -> Option<usize> {
    let name: Vec<char> = fold(name).chars().collect();
    let query: Vec<char> = fold(query).chars().collect();
    let Some(first) = query.first() else {
        return Some(0);
    };
    let fits = |start: usize| {
        let mut rest = query.iter().peekable();
        for c in &name[start..] {
            if rest.peek() == Some(&c) {
                rest.next();
            }
        }
        rest.peek().is_none()
    };
    let starts: Vec<usize> = (0..name.len()).filter(|i| name[*i] == *first).collect();
    let word_start = |i: usize| i == 0 || matches!(name[i - 1], ' ' | '-' | '_' | '/' | '.');
    if starts.iter().any(|i| word_start(*i) && fits(*i)) {
        return Some(0);
    }
    starts.into_iter().find(|i| fits(*i)).map(|i| i + 1)
}

/// Message for the footer, until it expires.
pub struct Status {
    pub text: String,
    pub error: bool,
    pub since: Instant,
}

impl Status {
    pub fn expired(&self, now: Instant) -> bool {
        let time = if self.error { ERROR_TIME } else { MESSAGE_TIME };
        now.saturating_duration_since(self.since) >= time
    }
}

/// Of the first load. Nothing else on screen means anything until it is `Ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadState {
    Loading,
    /// Why not, ready to show.
    Failed(String),
    /// The worker thread is gone: nothing can load again, only leaving is left.
    Stopped(String),
    Ready,
}

impl LoadState {
    /// Whether the first load is over without data.
    pub fn is_failed(&self) -> bool {
        matches!(self, LoadState::Failed(_) | LoadState::Stopped(_))
    }
}

/// `ctrl+c`, which ends the session whatever the mode.
pub fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

/// Where the user is, to tell afterwards whether they moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewpoint {
    view: View,
    focus: Focus,
    /// `None` only when the list has no rows.
    selected: Option<RowId>,
    /// The open task and its highlighted subtask.
    detail: Option<(Uuid, Option<Uuid>)>,
}

/// Where the last frame drew each panel, for the mouse. Filled while drawing; a panel
/// that was not drawn has none, so it cannot be clicked.
#[derive(Debug, Clone, Default)]
pub struct FrameMap {
    pub sidebar: Option<PanelMap<View>>,
    /// The row each line of the list shows.
    pub list: Option<PanelMap<usize>>,
    pub detail: Option<Rect>,
    /// The detail's text as laid out, to select it.
    pub detail_text: Option<DetailText>,
    /// The button at the top that shows the sidebar or goes back to the list.
    pub nav: Option<(Rect, Nav)>,
    /// There is room for the detail beside the list, so opening a task leaves the
    /// focus in the list.
    pub beside: bool,
}

/// Where a button at the top of the screen leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// The sidebar, as `b` shows it.
    Sidebar,
    /// The list, from a detail that took its place.
    List,
}

/// A panel on screen, and what each of its visible lines stands for.
#[derive(Debug, Clone, Default)]
pub struct PanelMap<T> {
    /// The whole panel, its frame included.
    pub area: Rect,
    /// Where its lines are drawn.
    pub inner: Rect,
    /// One entry per line from the top of `inner`; `None` for one that means nothing.
    pub lines: Vec<Option<T>>,
}

impl<T: Copy> PanelMap<T> {
    /// What the line under the pointer stands for, if anything.
    fn line_at(&self, at: Position) -> Option<T> {
        if !self.inner.contains(at) {
            return None;
        }
        self.lines
            .get(usize::from(at.y - self.inner.y))
            .copied()
            .flatten()
    }
}

/// The panel the keys act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    List,
    Detail,
}

/// What `space` and the other keys for a task act on right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Nothing,
    Section { collapsed: bool },
    Task { completed: bool },
}

/// What the footer hints depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent facts about the screen; the footer's own props replace this type in #413"
)]
pub struct HintContext {
    pub focus: Focus,
    pub target: Target,
    /// A search is narrowing the list.
    pub filtered: bool,
    pub task_open: bool,
    /// The view is a project that can be deleted.
    pub project_deletable: bool,
    /// The open task is a subtask whose parent the view lists.
    pub to_parent: bool,
}

/// What the server answered to a search.
struct Results {
    search: Search,
    /// Best matches first, before the rule of the view.
    hits: Vec<Task>,
    /// Those of them that were loaded when it came. If a reload that always brings one
    /// no longer does, it is gone; any other may just be newer than the last reload, or
    /// too old for every reload to bring.
    loaded: HashSet<Uuid>,
}

/// The open task. It outlives the focus: moving to the list leaves it on screen.
pub struct Detail {
    task: Uuid,
    /// First visible line, capped by drawing at the last screenful.
    scroll: Cell<usize>,
    /// The highlighted subtask, which keys act on instead of the task.
    subtask: Option<Uuid>,
}

impl Detail {
    fn new(task: Uuid) -> Self {
        Detail {
            task,
            scroll: Cell::new(0),
            subtask: None,
        }
    }
}

/// Work for the server, produced by key handling.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Reload,
    SetDone(Uuid, bool),
    Add {
        project: Option<Uuid>,
        parent: Option<Uuid>,
        title: String,
        due_today: bool,
        /// A date typed after `@`; it wins over `due_today`.
        due: Option<NaiveDate>,
    },
    SetTitle(Uuid, String),
    /// Raw due text as typed; empty clears the date.
    SetDue(Uuid, String),
    /// A due date picked with a key, no parsing needed.
    SetDueDate(Uuid, NaiveDate),
    EditNotes(Uuid),
    /// The notes typed in the TUI, saved as they are.
    SetNotes(Uuid, String),
    RenameProject(Uuid, String),
    /// The task, then the project it goes to.
    Move(Uuid, Uuid),
    /// Counts the subtasks of a task, to ask before deleting it.
    AskDeleteTask(Uuid),
    Delete(Uuid),
    /// Places the task right next to a sibling.
    Reorder(Uuid, Anchor),
    /// Reverts the latest change in [`App::undo`].
    Undo,
    /// Counts the tasks of a project, to ask before deleting them with it.
    AskDeleteProject(Uuid),
    DeleteProject(Uuid),
}

/// A task moved with `J`/`K` whose new place is yet to be saved.
#[derive(Debug, Clone, Copy)]
struct PendingReorder {
    id: Uuid,
    /// Where it goes, as the server will be told.
    anchor: Anchor,
    /// Where it was before the presses, to go back to if the write fails.
    saved: Option<Anchor>,
    /// When it is saved, unless another press comes first.
    at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Live {
    Connecting,
    Connected,
    Offline(Offline),
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "every piece of TUI state lives in one struct; split into state slices in #414"
)]
pub struct App {
    pub load_state: LoadState,
    /// Since when something is on its way to the server.
    pending_since: Option<Instant>,
    /// Since when a write has not ended.
    writing_since: Option<Instant>,
    /// The spinner frame to draw, if any.
    pub spinner: Option<usize>,
    /// A write is taking long enough to say so.
    pub slow_write: bool,
    pub projects: Vec<ProjectSummary>,
    pub tasks: Vec<Task>,
    pub today: NaiveDate,
    pub view: View,
    /// The home project: the starting directory's, or under `--follow` the one followed
    /// last. It gets the ▸ in the sidebar, `0` goes to it, and new tasks go to it from the
    /// global views.
    pub home_project: Option<Uuid>,
    /// The place `--follow` moved to last, waiting for data and for nothing being typed.
    followed: Option<ProjectIdentity>,
    pub done: CompletedFilter,
    /// Completed tasks older than yesterday on the server, counted rather than loaded.
    pub older: TaskCount,
    /// Where each project is on this machine, as shown; one made elsewhere has no entry.
    pub paths: HashMap<Uuid, String>,
    /// How many of them to load while they are shown; reaching the end raises it a page.
    pub older_limit: u64,
    /// A larger [`Self::older_limit`] is on its way; keys near the end ask for no more.
    older_page_asked: bool,
    pub filter: String,
    /// The latest answer to a search. It stays while the next one is on its way.
    results: Option<Results>,
    /// When the search that is due goes to the server.
    pub search_at: Option<Instant>,
    /// A task just written that the search has yet to find, to select when it does.
    select_when_found: Option<Uuid>,
    /// Subtasks fetched for tasks opened from the results, which may not be loaded.
    found_subtasks: Vec<Task>,
    /// Moves made with `J`/`K` that the server has yet to be told, in the order they were
    /// made. Only the last one gathers the presses that follow on the same task.
    reorders: Vec<PendingReorder>,
    /// The task of the move on its way, and where it was before.
    reorder_sent: Option<(Uuid, Option<Anchor>)>,
    /// The tasks whose subtasks came since the last reload.
    fresh_subtasks: HashSet<Uuid>,
    pub collapsed: HashSet<(View, SectionKey)>,
    /// Rows as shown; rebuilt by `refresh_rows` whenever `tasks`, `projects`, `view`,
    /// `filter`, `results`, `done`, `collapsed`, `today` or `older` change.
    rows: Vec<Row>,
    pub selected: usize,
    /// The list shows no selection: the open task was deleted, and nothing took its place
    /// on purpose. `selected` still tracks the row, so the next move starts from there.
    unselected: bool,
    /// First visible row of the list, kept between frames so moving the selection
    /// does not scroll until it reaches an edge.
    pub list_offset: Cell<usize>,
    /// First visible row of the footer input, kept between frames so the text only
    /// scrolls when the cursor reaches an edge.
    pub input_offset: Cell<usize>,
    /// First visible row of the help popup.
    pub help_offset: Cell<usize>,
    /// Largest `help_offset` for the current window, 0 when the help fits; set when
    /// drawing it.
    pub help_last: Cell<usize>,
    /// First visible row of the popup that chooses a project.
    pub move_offset: Cell<usize>,
    pub focus: Focus,
    detail: Option<Detail>,
    /// Show the sidebar when the terminal is wide enough for it.
    pub sidebar: bool,
    /// Whether the terminal is wide enough for the sidebar.
    pub sidebar_fits: bool,
    /// First visible line of the sidebar, capped by drawing at the last screenful.
    pub sidebar_offset: Cell<usize>,
    /// The view and the sidebar's height when it last brought the view into sight.
    pub sidebar_shown_view: Cell<Option<(View, u16)>>,
    /// Where the last frame drew each panel, for the mouse.
    pub frame_map: RefCell<FrameMap>,
    /// Text selected with the mouse in the detail.
    selection: Option<Selection>,
    /// Text to put on the terminal's clipboard, once the event loop gets to it.
    clipboard: Option<String>,
    /// Since when the sidebar logo is being drawn, stroke by stroke.
    pub logo_since: Option<Instant>,
    /// Whether the sidebar was on screen at the last tick: the logo draws itself
    /// whenever it comes into view, on start included.
    sidebar_shown: bool,
    /// Whether the logo was still being drawn at the last tick.
    animating: bool,
    pub mode: Mode,
    pub status: Option<Status>,
    /// The changes made in this session that `u` can revert, newest last.
    pub undo: Vec<Undo>,
    pub live: Live,
    /// Tasks changed elsewhere that stand out in the list, and since when.
    highlights: HashMap<Uuid, Instant>,
    /// Tasks this TUI wrote just now, whose events are not news.
    own_writes: Vec<(Uuid, Instant)>,
    /// The ones of them that the server confirmed; a failed write may or may not have gone through.
    confirmed_writes: Vec<(Uuid, Instant)>,
    /// The last click on a row of the list, and when, to tell a double click.
    last_click: Option<(Instant, RowId)>,
    /// Changes announced by the server, waiting for the reload that shows what they did.
    pending_changes: Vec<TaskChange>,
    /// What the footer says about changes outside the list, and the status it was set as.
    offscreen_changes: OffscreenChanges,
    /// The server's version, while the live connection is up.
    pub server_version: Option<String>,
    /// Colors for the terminal's background and what it can show.
    pub theme: Theme,
    /// Show Nerd Font icons (the `tui.icons` setting).
    pub icons: bool,
    pub server_label: String,
    /// Whether the server runs on this machine, for its icon.
    pub server_is_local: bool,
    pub quit: bool,
}

impl App {
    pub fn new(home_project: Option<Uuid>, today: NaiveDate, server_label: String) -> Self {
        App {
            load_state: LoadState::Ready,
            pending_since: None,
            writing_since: None,
            spinner: None,
            slow_write: false,
            projects: Vec::new(),
            tasks: Vec::new(),
            today,
            view: home_project.map_or(View::Today, View::Project),
            home_project,
            followed: None,
            done: CompletedFilter::Recent,
            older: TaskCount::default(),
            paths: HashMap::new(),
            older_limit: DONE_PAGE,
            older_page_asked: false,
            filter: String::new(),
            results: None,
            search_at: None,
            select_when_found: None,
            found_subtasks: Vec::new(),
            reorders: Vec::new(),
            reorder_sent: None,
            fresh_subtasks: HashSet::new(),
            collapsed: HashSet::new(),
            rows: Vec::new(),
            selected: 0,
            unselected: false,
            list_offset: Cell::new(0),
            input_offset: Cell::new(0),
            help_offset: Cell::new(0),
            help_last: Cell::new(0),
            move_offset: Cell::new(0),
            focus: Focus::List,
            detail: None,
            sidebar: true,
            sidebar_fits: true,
            sidebar_offset: Cell::new(0),
            sidebar_shown_view: Cell::new(None),
            frame_map: RefCell::new(FrameMap::default()),
            selection: None,
            clipboard: None,
            logo_since: None,
            sidebar_shown: false,
            animating: false,
            mode: Mode::Normal,
            status: None,
            undo: Vec::new(),
            live: Live::Connecting,
            highlights: HashMap::new(),
            own_writes: Vec::new(),
            confirmed_writes: Vec::new(),
            last_click: None,
            pending_changes: Vec::new(),
            offscreen_changes: OffscreenChanges::default(),
            server_version: None,
            theme: Theme::default(),
            icons: false,
            server_label,
            server_is_local: false,
            quit: false,
        }
    }

    /// Replaces the data, keeping the selection on the same row when it still exists.
    /// When the open task was deleted, here or elsewhere, the detail closes and the list
    /// shows nothing selected, rather than opening whatever takes its place; a deleted
    /// subtask goes back to its parent, if the view lists it.
    pub fn set_data(&mut self, projects: Vec<ProjectSummary>, tasks: Vec<Task>) {
        let open = self.open_task().map(|t| (t.id, t.parent_id));
        let open_selected =
            open.is_some_and(|(id, _)| self.selected_task().is_some_and(|t| t.id == id));
        self.projects = projects;
        self.tasks = tasks;
        if let View::Project(id) = self.view
            && !self.projects.iter().any(|p| p.project.id == id)
        {
            self.view = View::Today;
        }
        if let Some(home) = self.home_project
            && !self.projects.iter().any(|p| p.project.id == home)
        {
            self.home_project = None;
        }
        self.fresh_subtasks.clear();
        self.reapply_reorders();
        self.search_soon();
        match open.filter(|(id, _)| self.is_gone(*id)) {
            Some((_, parent)) => self.open_task_deleted(parent, open_selected),
            None => self.refresh_rows(),
        }
        if let Some(detail) = &self.detail
            && detail.subtask.is_some_and(|id| self.is_gone(id))
        {
            self.highlight_subtask(None);
        }
    }

    /// The open task is gone: closes it, then opens its parent if the view lists it, or
    /// else leaves nothing selected if the list was on it.
    fn open_task_deleted(&mut self, parent: Option<Uuid>, was_selected: bool) {
        let focus = self.focus;
        // Closed first, so that the rows have no detail to move to the next task.
        self.close_detail();
        self.refresh_rows();
        let listed = |id: Uuid| move |r: &Row| matches!(r, Row::Task { id: t, .. } if *t == id);
        match parent.filter(|p| self.rows.iter().any(listed(*p))) {
            Some(parent) => {
                self.select_task(parent);
                self.open_detail();
                self.focus = focus;
            }
            None if was_selected => self.unselected = true,
            None => {}
        }
    }

    /// Whether a task is known to be gone: no reload brings it, and no search shows it
    /// but as one a reload has shown to be gone.
    fn is_gone(&self, id: Uuid) -> bool {
        if self.tasks.iter().any(|t| t.id == id) {
            return false;
        }
        match self.found_tasks().find(|t| t.id == id) {
            None => true,
            Some(hit) => {
                self.results
                    .as_ref()
                    .is_some_and(|r| r.loaded.contains(&id))
                    && self.reloads_bring(hit)
            }
        }
    }

    /// What the worker is doing, for what the screen says about it. `writing` is whether
    /// something is being saved.
    pub fn set_work(&mut self, pending: bool, writing: bool, now: Instant) {
        self.pending_since = pending.then(|| self.pending_since.unwrap_or(now));
        self.writing_since = writing.then(|| self.writing_since.unwrap_or(now));
    }

    /// The project of the starting directory, for [`Self::go_home`]. Under `--follow`,
    /// [`Self::open_followed`] replaces it with the project followed.
    pub fn set_home(&mut self, id: Uuid) {
        self.home_project = Some(id);
    }

    /// Opens the project to start on, once there is data to name it; an explicit `--all`
    /// stays.
    pub fn go_home(&mut self) {
        if let Some(id) = self.home_project
            && self.view != View::All
        {
            self.view = View::Project(id);
        }
    }

    /// Whether the key does anything before the first data has come.
    pub fn key_works_at_start(&self, key: KeyEvent) -> bool {
        self.key_quits(key)
            || (keymap::action(key) == Some(Action::Reload)
                && !matches!(self.load_state, LoadState::Stopped(_)))
    }

    /// Moves to another day, which moves tasks between sections.
    pub fn set_today(&mut self, today: NaiveDate) {
        self.today = today;
        self.refresh_rows();
    }

    /// Remembers a change for `u`, forgetting the oldest beyond [`undo::LIMIT`].
    pub fn push_undo(&mut self, entry: Undo) {
        self.undo.push(entry);
        self.trim_undo();
    }

    /// Puts back an entry that failed to revert, under the newer ones, `depth` entries
    /// from the bottom (less if older ones were forgotten meanwhile).
    pub fn restore_undo(&mut self, entry: Undo, depth: usize) {
        self.undo.insert(depth.min(self.undo.len()), entry);
        self.trim_undo();
    }

    fn trim_undo(&mut self) {
        if self.undo.len() > undo::LIMIT {
            self.undo.remove(0);
        }
    }

    /// Shows a message in the footer, its time starting now even if it is already shown.
    pub fn set_status(&mut self, text: impl Into<String>, error: bool) {
        self.status = Some(Status {
            text: text.into(),
            error,
            since: Instant::now(),
        });
    }

    /// Remembers that this TUI just wrote the task, so that its events are not news.
    pub fn note_own_write(&mut self, id: Uuid, now: Instant) {
        self.own_writes.push((id, now));
    }

    /// Remembers that the server confirmed a write of the task.
    pub fn note_confirmed_write(&mut self, id: Uuid, now: Instant) {
        self.confirmed_writes.push((id, now));
    }

    /// Whether the task has a change announced that no reload has shown yet.
    pub fn has_pending_change(&self, id: Uuid) -> bool {
        self.pending_changes.iter().any(|change| change.id == id)
    }

    /// Whether the server confirmed a write of the task by this TUI that had ended by `at`.
    pub fn wrote_before(&self, id: Uuid, at: Instant) -> bool {
        self.confirmed_writes
            .iter()
            .any(|(written, ended)| *written == id && *ended <= at)
    }

    /// Keeps a change announced by the server until the reload that shows its effect.
    pub fn queue_change(&mut self, change: TaskChange) {
        self.pending_changes.push(change);
    }

    /// How many changes are waiting for a reload.
    pub fn pending_changes(&self) -> usize {
        self.pending_changes.len()
    }

    /// [`Self::apply_changes`] for the first `count` changes; the others came too late
    /// for the reload that just ended and wait for the next one.
    pub fn apply_changes_before(&mut self, count: usize, now: Instant) {
        let late = self.pending_changes.split_off(count);
        self.apply_changes(now);
        self.pending_changes = late;
    }

    /// Once the data is reloaded: makes the rows of tasks changed elsewhere stand out, and
    /// tells in the footer about the changes the list does not show. What this TUI wrote
    /// itself is skipped.
    pub fn apply_changes(&mut self, now: Instant) {
        let changes = std::mem::take(&mut self.pending_changes);
        // A footer message with an error in it is not worth replacing.
        let footer = !self.status.as_ref().is_some_and(|s| s.error);
        // The counts go on only while the footer still shows them.
        if self.status.as_ref().map(|s| s.since) != self.offscreen_changes.shown {
            self.offscreen_changes.counts.clear();
        }
        let mut counted = false;
        for change in changes {
            if self.own_writes.iter().any(|(id, _)| *id == change.id) {
                continue;
            }
            let in_list = change.kind != ChangeKind::Deleted
                && self
                    .rows
                    .iter()
                    .any(|row| matches!(row, Row::Task { id, .. } if *id == change.id));
            if in_list {
                self.highlights.insert(change.id, now);
            } else if footer {
                let counts = &mut self.offscreen_changes.counts;
                let at = counts
                    .iter()
                    .position(|(project, ..)| *project == change.project_id)
                    .unwrap_or_else(|| {
                        counts.push((change.project_id, 0, 0));
                        counts.len() - 1
                    });
                match change.kind {
                    ChangeKind::Created => counts[at].1 += 1,
                    ChangeKind::Updated | ChangeKind::Deleted => counts[at].2 += 1,
                }
                counted = true;
            }
        }
        if counted {
            let mut parts = Vec::new();
            for &(project, created, changed) in &self.offscreen_changes.counts {
                let name = self.project_name(project).into_owned();
                if created > 0 {
                    parts.push(fl!(
                        "tui-elsewhere-created",
                        count = created,
                        name = name.as_str()
                    ));
                }
                if changed > 0 {
                    parts.push(fl!(
                        "tui-elsewhere-changed",
                        count = changed,
                        name = name.as_str()
                    ));
                }
            }
            self.set_status(parts.join(", "), false);
            self.offscreen_changes.shown = self.status.as_ref().map(|s| s.since);
        }
    }

    pub fn is_highlighted(&self, id: Uuid) -> bool {
        self.highlights.contains_key(&id)
    }

    /// Time left until the next highlight fades, so that the screen is repainted then.
    pub fn next_expiry(&self, now: Instant) -> Option<Duration> {
        self.highlights
            .values()
            .map(|since| (*since + HIGHLIGHT_FOR).saturating_duration_since(now))
            .min()
    }

    /// Per-frame bookkeeping: starts the logo when the sidebar comes into view, moves
    /// to a new day and lets the footer message expire. Returns whether to redraw.
    pub fn tick(&mut self, now: Instant, today: NaiveDate, sidebar_visible: bool) -> bool {
        let mut redraw = false;
        if sidebar_visible && !self.sidebar_shown {
            self.logo_since = Some(now);
        }
        self.sidebar_shown = sidebar_visible;
        // The sidebar under the focus is gone: a window wide enough for its column while
        // that is hidden.
        if !sidebar_visible && self.focus == Focus::Sidebar {
            self.focus = Focus::List;
            redraw = true;
        }
        // One more frame after the last one leaves the logo at rest.
        let was_animating = self.animating;
        self.animating = ui::logo_animating_at(self, now);
        if self.animating || was_animating {
            redraw = true;
        }
        if today != self.today {
            self.set_today(today);
            redraw = true;
        }
        let highlighted = self.highlights.len();
        self.highlights
            .retain(|_, since| now.saturating_duration_since(*since) < HIGHLIGHT_FOR);
        redraw |= self.highlights.len() != highlighted;
        self.own_writes
            .retain(|(_, at)| now.saturating_duration_since(*at) < OWN_WRITE_FOR);
        self.confirmed_writes
            .retain(|(_, at)| now.saturating_duration_since(*at) < OWN_WRITE_FOR);
        if self.status.as_ref().is_some_and(|s| s.expired(now)) {
            self.status = None;
            redraw = true;
        }
        let waited = |since: Option<Instant>| since.map(|at| now.saturating_duration_since(at));
        let spinner = waited(self.pending_since).and_then(ui::spinner_frame);
        let slow_write = waited(self.writing_since).is_some_and(|time| time >= SLOW_WRITE);
        redraw |= spinner != self.spinner || slow_write != self.slow_write;
        self.spinner = spinner;
        self.slow_write = slow_write;
        redraw
    }

    /// Whether the logo was still being drawn at the last tick.
    pub fn animating(&self) -> bool {
        self.animating
    }

    /// Whether something is being searched for. Spaces search for nothing.
    pub fn search_active(&self) -> bool {
        Search::of(self).is_some()
    }

    /// Sets what is searched for. An empty search clears at once, with no request; any
    /// other goes to the server when typing stops, and the list stays until it answers.
    fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        if self.search_active() {
            self.search_at = Some(Instant::now() + SEARCH_DEBOUNCE);
            return;
        }
        self.search_at = None;
        self.select_when_found = None;
        self.results = None;
        self.found_subtasks.clear();
        self.fresh_subtasks.clear();
        self.refresh_rows();
    }

    /// The search box changed.
    fn search_typed(&mut self, filter: String) {
        self.set_filter(filter);
        if !self.search_active() {
            self.select_first_task();
        }
    }

    /// Runs the active search again, as soon as the wait for typing to stop allows.
    fn search_soon(&mut self) {
        if self.search_active() {
            self.search_at.get_or_insert_with(Instant::now);
        }
    }

    /// The search to send at `now`, if one is due.
    pub fn search_due(&self, now: Instant) -> Option<Search> {
        self.search_at
            .is_some_and(|at| at <= now)
            .then(|| Search::of(self))
            .flatten()
    }

    /// The search that was due is on its way.
    pub fn search_sent(&mut self) {
        self.search_at = None;
    }

    /// Takes in the answer to a search. An answer to anything but the search of the
    /// moment is dropped, which also means that one is still to be sent.
    pub fn search_ended(&mut self, search: Search, result: crate::error::Result<Vec<Task>>) {
        if Search::of(self).as_ref() != Some(&search) {
            self.search_soon();
            return;
        }
        match result {
            Ok(hits) => {
                let same = self.results.as_ref().is_some_and(|r| r.search == search);
                let known: HashSet<Uuid> = self.tasks.iter().map(|t| t.id).collect();
                let loaded = hits.iter().map(|t| t.id).filter(|id| known.contains(id));
                let loaded = loaded.collect();
                self.results = Some(Results {
                    search,
                    hits,
                    loaded,
                });
                self.refresh_rows();
                let shown = self.select_when_found.filter(|id| {
                    let is = |r: &Row| matches!(r, Row::Task { id: t, .. } if t == id);
                    self.rows.iter().any(is)
                });
                if let Some(id) = shown {
                    self.select_written(id);
                } else if !same {
                    self.select_first_task();
                    self.sync_detail();
                }
                // With a search still due, this answer may predate the write.
                if self.search_at.is_none() {
                    self.select_when_found = None;
                }
            }
            Err(e) => self.set_status(e.localized(), true),
        }
    }

    /// The results for the current view, once the server has answered.
    fn shown_results(&self) -> Option<&Results> {
        self.results
            .as_ref()
            .filter(|r| r.search.covers_view(self.view))
    }

    /// Whether the list shows what the server found.
    pub fn searched(&self) -> bool {
        self.shown_results().is_some()
    }

    /// The open task, when a search shows and its subtasks have not come: a result need
    /// not be loaded, and neither need its subtasks.
    pub fn subtasks_wanted(&self) -> Option<Uuid> {
        self.results.as_ref()?;
        let id = self.open_task()?.id;
        (!self.fresh_subtasks.contains(&id)).then_some(id)
    }

    /// Takes in the subtasks of a task opened from the results.
    pub fn subtasks_ended(&mut self, id: Uuid, result: crate::error::Result<Vec<Task>>) {
        if self.results.is_none() {
            return;
        }
        // Asked once per reload, whatever the answer.
        self.fresh_subtasks.insert(id);
        match result {
            Ok(subtasks) => {
                self.found_subtasks.retain(|t| t.parent_id != Some(id));
                self.found_subtasks.extend(subtasks);
                self.reapply_reorders();
            }
            Err(e) => self.set_status(e.localized(), true),
        }
    }

    /// Tasks known only through a search.
    fn found_tasks(&self) -> impl Iterator<Item = &Task> {
        self.results
            .iter()
            .flat_map(|r| &r.hits)
            .chain(&self.found_subtasks)
    }

    /// Rebuilds the rows and puts the selection back on the same task or section
    /// header. When that row is gone the selection stays where it was, within the
    /// list; when the list was empty, it goes to the first task.
    fn refresh_rows(&mut self) {
        let selected = self.rows.get(self.selected).cloned();
        self.rows = self.build_rows();
        let found = selected
            .as_ref()
            .and_then(|old| self.rows.iter().position(|r| r.same(old)));
        match (found, selected) {
            (Some(i), _) => self.selected = i,
            (None, None) => self.select_first_task(),
            (None, Some(_)) => {
                self.selected = self.selected.min(self.rows.len().saturating_sub(1));
                self.skip_section_header();
            }
        }
        self.sync_detail();
    }

    /// When the selection rests on a section header (the task it was on left and took
    /// its section along), moves it to the next task, or the previous one if none follows.
    fn skip_section_header(&mut self) {
        if !matches!(self.rows.get(self.selected), Some(Row::Section { .. })) {
            return;
        }
        let is_task = |r: &Row| matches!(r, Row::Task { .. });
        if let Some(i) = self.rows[self.selected..].iter().position(is_task) {
            self.selected += i;
        } else if let Some(i) = self.rows[..self.selected].iter().rposition(is_task) {
            self.selected = i;
        }
    }

    /// Puts the selection on the first task rather than on a section header, so the
    /// first key acts on a task.
    fn select_first_task(&mut self) {
        self.unselected = false;
        self.selected = self
            .rows
            .iter()
            .position(|r| matches!(r, Row::Task { .. }))
            .unwrap_or(0);
    }

    /// Moves the selection to a task, if the current view shows it.
    pub fn select_task(&mut self, id: Uuid) {
        if let Some(i) = self
            .rows
            .iter()
            .position(|r| matches!(r, Row::Task { id: t, .. } if *t == id))
        {
            self.select_row(i);
        }
    }

    /// Puts the selection on a row, showing it again if the list had none.
    fn select_row(&mut self, i: usize) {
        self.selected = i;
        self.unselected = false;
    }

    /// The row the keys act on: none while the list shows no selection.
    fn selected_row(&self) -> Option<&Row> {
        if self.unselected {
            None
        } else {
            self.rows.get(self.selected)
        }
    }

    /// Whether the list shows a selected row.
    pub fn has_selection(&self) -> bool {
        self.selected_row().is_some()
    }

    /// A loaded task, or else one a search found.
    pub fn task(&self, id: Uuid) -> Option<&Task> {
        let is = |t: &&Task| t.id == id;
        self.tasks
            .iter()
            .find(is)
            .or_else(|| self.found_tasks().find(is))
    }

    /// Subtasks of a task, done or not, in the order the detail lists them: the open
    /// ones first, then the completed ones, the most recent first.
    pub fn subtasks(&self, id: Uuid) -> Vec<&Task> {
        let mut seen = HashSet::new();
        let mut subtasks: Vec<&Task> = self
            .tasks
            .iter()
            .chain(self.found_tasks())
            .filter(|t| t.parent_id == Some(id) && seen.insert(t.id))
            .collect();
        subtasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
        subtasks
    }

    /// The task shown in the detail panel.
    pub fn open_task(&self) -> Option<&Task> {
        self.task(self.detail.as_ref()?.task)
    }

    pub fn detail_open(&self) -> bool {
        self.open_task().is_some()
    }

    /// First visible line of the open task.
    pub fn detail_scroll(&self) -> Option<&Cell<usize>> {
        self.detail.as_ref().map(|d| &d.scroll)
    }

    /// The highlighted subtask, if it still belongs to the open task.
    pub fn detail_subtask(&self) -> Option<&Task> {
        let detail = self.detail.as_ref()?;
        detail
            .subtask
            .and_then(|id| self.task(id))
            .filter(|t| t.parent_id == Some(detail.task))
    }

    /// The parent of the open task, when it is a subtask and the view lists the parent:
    /// where ← goes from the open task, instead of the list.
    pub fn parent_in_view(&self) -> Option<Uuid> {
        let parent = self.open_task()?.parent_id?;
        self.rows
            .iter()
            .any(|r| matches!(r, Row::Task { id, .. } if *id == parent))
            .then_some(parent)
    }

    /// The state of the keys, for the footer to offer only those that do something.
    pub fn hint_context(&self) -> HintContext {
        let task = |t: &Task| Target::Task {
            completed: t.is_completed(),
        };
        let target = if self.focus == Focus::Detail {
            self.detail_subtask()
                .or(self.open_task())
                .map_or(Target::Nothing, task)
        } else {
            match self.selected_row() {
                Some(Row::Section { collapsed, .. }) => Target::Section {
                    collapsed: *collapsed,
                },
                _ => self.selected_task().map_or(Target::Nothing, task),
            }
        };
        HintContext {
            focus: self.focus,
            target,
            filtered: self.search_active(),
            task_open: self.detail_open(),
            project_deletable: self.deletable_project().is_some(),
            to_parent: self.parent_in_view().is_some(),
        }
    }

    /// Opens the selected task from its top, with no subtask highlighted.
    fn open_detail(&mut self) {
        self.detail = self.selected_task().map(|t| Detail::new(t.id));
    }

    /// Moves to the open task, opening the selected one if there is none.
    fn focus_detail(&mut self) {
        if self.detail.is_none() {
            self.open_detail();
        }
        if self.detail.is_some() {
            self.focus = Focus::Detail;
        }
    }

    fn close_detail(&mut self) {
        // The subtask moved in it goes out of sight.
        self.flush_reorders(Instant::now());
        self.detail = None;
        if self.focus == Focus::Detail {
            self.focus = Focus::List;
        }
    }

    fn highlight_subtask(&mut self, id: Option<Uuid>) {
        if let Some(detail) = &mut self.detail {
            detail.subtask = id;
        }
    }

    /// Keeps the detail on the selected task. On a section header there is no selected
    /// task, so it stays on the last one rather than reflowing the list at every header;
    /// it closes when that task is gone too.
    fn sync_detail(&mut self) {
        let Some(open) = self.detail.as_ref().map(|d| d.task) else {
            return;
        };
        match self.selected_task().map(|t| t.id) {
            Some(id) if id != open => self.detail = Some(Detail::new(id)),
            None if self.task(open).is_none() => self.close_detail(),
            _ => {}
        }
    }

    /// Empties the subtask input, which stays open after a subtask was saved, ready for
    /// the next one.
    pub fn added(&mut self) {
        if let Mode::Input(input) = &mut self.mode
            && matches!(input.kind, InputKind::Add { .. })
        {
            input.clear();
            self.input_offset.set(0);
        }
    }

    /// The add input as its task goes to the server. The New task prompt closes; the
    /// subtask prompt stays open, emptied for the next subtask.
    pub fn take_added(&mut self) -> Option<Input> {
        let input = match &self.mode {
            Mode::Input(input) if matches!(input.kind, InputKind::Add { .. }) => input.clone(),
            _ => return None,
        };
        if matches!(input.kind, InputKind::Add { parent: None, .. }) {
            self.mode = Mode::Normal;
            self.input_offset.set(0);
        } else {
            self.added();
        }
        Some(input)
    }

    /// Brings back the text of a task that could not be added: into the add input if it
    /// is open and empty, or by reopening the prompt if nothing else has been opened and
    /// the user is still at `viewpoint`. Returns whether it did.
    pub fn restore_added(&mut self, added: &Input, viewpoint: &Viewpoint) -> bool {
        let still = self.still_at(viewpoint);
        match &mut self.mode {
            Mode::Input(input)
                if matches!(input.kind, InputKind::Add { .. }) && input.text.is_empty() =>
            {
                input.cursor = added.text.chars().count();
                input.text = added.text.clone();
                true
            }
            Mode::Normal if still => {
                let mut input = added.clone();
                input.cursor = input.text.chars().count();
                self.mode = Mode::Input(input);
                self.input_offset.set(0);
                true
            }
            _ => false,
        }
    }

    /// Where the user is now.
    pub fn viewpoint(&self) -> Viewpoint {
        Viewpoint {
            view: self.view,
            focus: self.focus,
            selected: self.rows.get(self.selected).map(Row::id),
            detail: self.detail.as_ref().map(|d| (d.task, d.subtask)),
        }
    }

    /// Whether the user has stayed there. An empty list has no selection to lose.
    pub fn still_at(&self, viewpoint: &Viewpoint) -> bool {
        let now = self.viewpoint();
        (viewpoint.selected.is_none() || viewpoint.selected == now.selected)
            && (now.view, now.focus, now.detail)
                == (viewpoint.view, viewpoint.focus, viewpoint.detail)
    }

    /// Selects a task just written. A search only lists it once it has run again.
    fn select_written(&mut self, id: Uuid) {
        self.select_task(id);
        self.sync_detail();
        let selected = self.selected_task().is_some_and(|t| t.id == id);
        self.select_when_found = (self.search_active() && !selected).then_some(id);
    }

    /// Shows a task just added: under the open task when the keys are there, otherwise
    /// in the list.
    pub fn select_added(&mut self, id: Uuid) {
        if self.focus == Focus::Detail {
            self.highlight_subtask(Some(id));
        } else {
            self.select_written(id);
        }
    }

    /// The name to show for a project (the inbox is translated).
    pub fn project_name(&self, id: Uuid) -> Cow<'_, str> {
        self.projects
            .iter()
            .find(|p| p.project.id == id)
            .map_or(Cow::Borrowed("?"), |p| {
                crate::i18n::project_name(&p.project)
            })
    }

    /// The name of the project a new task of `input` goes to, shown in the add input; the
    /// inbox when it names none. `None` for the other inputs.
    pub fn add_target_name(&self, input: &Input) -> Option<Cow<'_, str>> {
        match input.kind {
            InputKind::Add { project, .. } => Some(self.project_name(project.or(self.inbox())?)),
            _ => None,
        }
    }

    pub fn inbox(&self) -> Option<Uuid> {
        self.projects
            .iter()
            .find(|p| p.project.kind == ProjectKind::Inbox)
            .map(|p| p.project.id)
    }

    /// Views in sidebar order: the three smart views, the inbox, then projects in the
    /// server's order (most used first). The stable sort only makes sure the inbox is first.
    pub fn views(&self) -> Vec<View> {
        let mut views = vec![View::Today, View::Upcoming, View::All];
        let mut projects: Vec<_> = self.projects.iter().map(|p| &p.project).collect();
        projects.sort_by_key(|p| p.kind != ProjectKind::Inbox);
        views.extend(projects.into_iter().map(|p| View::Project(p.id)));
        views
    }

    /// Keeps one path per project: the first by name, so the header doesn't jump between
    /// the paths of a project that has several on this machine.
    pub fn set_paths(&mut self, paths: Vec<ProjectPath>) {
        self.paths.clear();
        for ProjectPath { project_id, path } in paths {
            self.paths
                .entry(project_id)
                .and_modify(|kept| {
                    if path < *kept {
                        kept.clone_from(&path);
                    }
                })
                .or_insert(path);
        }
        // Here and not when drawing: it looks at the file system.
        for path in self.paths.values_mut() {
            *path = nudo_core::config::tilde(Path::new(path.as_str()));
        }
    }

    /// Where the project of a view is on this machine, for the header.
    pub fn view_path(&self, view: View) -> Option<&str> {
        match view {
            View::Project(id) => self.paths.get(&id).map(String::as_str),
            _ => None,
        }
    }

    /// Whether a view is a project that is a git repo, for the header.
    pub fn view_is_git(&self, view: View) -> bool {
        self.view_kind(view) == Some(ProjectKind::Git)
    }

    /// Whether a view is the inbox, for its icon.
    pub fn view_is_inbox(&self, view: View) -> bool {
        self.view_kind(view) == Some(ProjectKind::Inbox)
    }

    fn view_kind(&self, view: View) -> Option<ProjectKind> {
        let View::Project(id) = view else {
            return None;
        };
        self.projects
            .iter()
            .find(|p| p.project.id == id)
            .map(|p| p.project.kind)
    }

    pub fn view_title(&self, view: View) -> String {
        match view {
            View::Today => fl!("tui-view-today"),
            View::Upcoming => fl!("tui-view-upcoming"),
            View::All => fl!("tui-view-all"),
            View::Project(id) => self.project_name(id).into_owned(),
        }
    }

    /// Open tasks a view shows, for the sidebar counts.
    pub fn view_count(&self, view: View) -> usize {
        self.tasks
            .iter()
            .filter(|t| !t.is_completed() && self.in_view(t, view))
            .count()
    }

    /// Overdue tasks of a project view, as the server counted them for the sidebar.
    pub fn overdue_count(&self, view: View) -> u64 {
        match view {
            View::Project(id) => self
                .projects
                .iter()
                .find(|p| p.project.id == id)
                .map_or(0, |p| p.overdue_tasks),
            _ => 0,
        }
    }

    pub fn yesterday(&self) -> NaiveDate {
        self.today.pred_opt().unwrap_or(self.today)
    }

    /// Section of a completed task under `done`, or `None` when it is hidden. The day
    /// it was completed on is the client's, like "today".
    fn done_section(&self, task: &Task, done: CompletedFilter) -> Option<SectionKey> {
        let day = task.completed_at?.with_timezone(&Local).date_naive();
        if day >= self.today {
            (done != CompletedFilter::Hidden).then_some(SectionKey::Today)
        } else if day == self.yesterday() {
            matches!(done, CompletedFilter::Recent | CompletedFilter::All)
                .then_some(SectionKey::Yesterday)
        } else {
            (done == CompletedFilter::All).then_some(SectionKey::Completed)
        }
    }

    /// Whether the current view lists a task under `done`. Completed tasks show in
    /// every view but Upcoming, whatever their due date.
    fn shown(&self, task: &Task, done: CompletedFilter) -> bool {
        if !task.is_completed() {
            return self.in_view(task, self.view);
        }
        self.done_section(task, done).is_some() && self.done_in_view(task.project_id)
    }

    /// Whether the current view lists completed tasks of a project.
    fn done_in_view(&self, project: Uuid) -> bool {
        match self.view {
            View::Upcoming => false,
            View::Project(id) => project == id,
            View::Today | View::All => true,
        }
    }

    /// Older completed tasks the current view would list, loaded or not.
    pub fn older_in_view(&self) -> u64 {
        match self.view {
            View::Upcoming => 0,
            View::Project(id) => self.older.by_project.get(&id).copied().unwrap_or(0),
            View::Today | View::All => self.older.total,
        }
    }

    /// Older completed tasks of the current view still on the server.
    pub fn older_not_loaded(&self) -> u64 {
        let loaded = self
            .tasks
            .iter()
            .filter(|t| {
                self.done_section(t, CompletedFilter::All) == Some(SectionKey::Completed)
                    && self.done_in_view(t.project_id)
            })
            .count();
        self.older_in_view().saturating_sub(loaded as u64)
    }

    /// What the list would show of completed tasks under `done`: the loaded ones, and
    /// whether older ones (maybe not loaded yet) would appear.
    fn done_shown(&self, done: CompletedFilter) -> (HashSet<Uuid>, bool) {
        let loaded = self
            .tasks
            .iter()
            .filter(|t| t.is_completed() && self.shown(t, done))
            .map(|t| t.id)
            .collect();
        (
            loaded,
            done == CompletedFilter::All && self.older_in_view() > 0,
        )
    }

    /// Moves to the next way of showing completed tasks, skipping those that would not
    /// change the list. Returns whether it moved to another one.
    pub fn cycle_done(&mut self) -> bool {
        let current = self.done_shown(self.done);
        let mut next = self.done.next();
        while next != self.done {
            if self.done_shown(next) != current {
                self.done = next;
                if next == CompletedFilter::All {
                    self.older_limit = DONE_PAGE;
                }
                self.refresh_rows();
                self.set_status(fl!("tui-done-shown", what = next.label()), false);
                return true;
            }
            next = next.next();
        }
        false
    }

    fn in_view(&self, task: &Task, view: View) -> bool {
        match view {
            View::Today => task.due_date.is_some_and(|d| d <= self.today),
            View::Upcoming => task.due_date.is_some_and(|d| d > self.today),
            View::All => true,
            View::Project(id) => task.project_id == id,
        }
    }

    /// Whether a view mixes projects (so each task shows its project).
    pub fn is_global(&self) -> bool {
        !matches!(self.view, View::Project(_))
    }

    /// Whether a search shows the task in the current view: an open one must belong to
    /// the view, and a completed one only to its project, whatever its due date.
    fn in_results(&self, task: &Task) -> bool {
        match self.view {
            View::Project(id) if task.is_completed() => task.project_id == id,
            _ if task.is_completed() => true,
            view => self.in_view(task, view),
        }
    }

    fn section_of(&self, task: &Task) -> SectionKey {
        if task.is_completed() {
            return self
                .done_section(task, self.done)
                .unwrap_or(SectionKey::Completed);
        }
        match task.due_date {
            None => SectionKey::NoDate,
            Some(d) if d < self.today => SectionKey::Overdue,
            Some(d) if d == self.today => SectionKey::Today,
            Some(d) if self.view == View::Upcoming => SectionKey::Date(d),
            Some(_) => SectionKey::Upcoming,
        }
    }

    pub fn section_title(&self, key: SectionKey) -> String {
        match key {
            SectionKey::Overdue => fl!("tui-section-overdue"),
            SectionKey::Today => fl!("tui-section-today"),
            SectionKey::Upcoming => fl!("tui-section-upcoming"),
            SectionKey::NoDate => fl!("tui-section-no-date"),
            SectionKey::Completed | SectionKey::CompletedResults => {
                fl!("tui-section-completed")
            }
            SectionKey::Yesterday => fl!("tui-section-yesterday"),
            SectionKey::Date(d) if Some(d) == self.today.checked_add_days(Days::new(1)) => {
                fl!("tui-section-tomorrow")
            }
            SectionKey::Date(d) => dates::weekday_short(d),
        }
    }

    /// The list as shown: section headers, then their tasks with subtasks indented
    /// under the parent.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Whether every reload brings the task, whatever `c` shows.
    fn reloads_bring(&self, task: &Task) -> bool {
        !task.is_completed() || self.done_section(task, CompletedFilter::Recent).is_some()
    }

    /// The results of a search, not nested, as that would break their order: the open
    /// tasks as the server ranked them, then the completed ones, the most recent first.
    /// Each with what the reloads know of it, so that a change shows without waiting for
    /// the search to run again, and without those a reload has shown to be gone.
    fn result_rows(&self, results: &Results) -> Vec<Row> {
        let loaded: HashMap<Uuid, &Task> = self.tasks.iter().map(|t| (t.id, t)).collect();
        let (open, mut completed): (Vec<&Task>, Vec<&Task>) = results
            .hits
            .iter()
            .filter_map(|hit| match loaded.get(&hit.id) {
                Some(task) => Some(*task),
                None => {
                    let gone = results.loaded.contains(&hit.id) && self.reloads_bring(hit);
                    (!gone).then_some(hit)
                }
            })
            .filter(|t| self.in_results(t))
            .partition(|t| !t.is_completed());
        completed.sort_by_key(|t| Reverse(t.completed_at));

        let row = |t: &&Task| Row::Task { id: t.id, depth: 0 };
        let mut rows: Vec<Row> = open.iter().map(row).collect();
        if !completed.is_empty() {
            let key = SectionKey::CompletedResults;
            let collapsed = self.collapsed.contains(&(self.view, key));
            rows.push(Row::Section {
                key,
                title: self.section_title(key),
                count: completed.len(),
                more: 0,
                collapsed,
            });
            if !collapsed {
                rows.extend(completed.iter().map(row));
            }
        }
        rows
    }

    fn build_rows(&self) -> Vec<Row> {
        if let Some(results) = self.shown_results() {
            return self.result_rows(results);
        }
        let shown: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| self.shown(t, self.done))
            .collect();
        let ids: HashSet<Uuid> = shown.iter().map(|t| t.id).collect();
        let mut children: HashMap<Uuid, Vec<&Task>> = HashMap::new();
        let mut sections: HashMap<SectionKey, Vec<&Task>> = HashMap::new();
        for task in &shown {
            match task.parent_id.filter(|p| ids.contains(p)) {
                Some(parent) => children.entry(parent).or_default().push(task),
                None => sections
                    .entry(self.section_of(task))
                    .or_default()
                    .push(task),
            }
        }

        // Completed tasks after the open ones of their section (today's, under Today),
        // the most recent first; subtasks the same under their task. Open tasks keep
        // the server order (the sort is stable), except that Overdue and Upcoming go
        // by due date, the earliest first, and No date reverses it: the newest task,
        // which the server puts last, comes first.
        for tasks in children.values_mut() {
            tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
        }
        for (key, tasks) in &mut sections {
            match key {
                SectionKey::Overdue | SectionKey::Upcoming => {
                    tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at), t.due_date));
                }
                SectionKey::NoDate => {
                    tasks.reverse();
                    tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
                }
                _ => tasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at))),
            }
        }
        // The sections in their declared order; the days of the Upcoming view, the
        // soonest first.
        let mut keys: Vec<_> = sections.keys().copied().collect();
        keys.sort();
        let mut rows = Vec::new();
        for key in keys {
            let tasks = &sections[&key];
            let count = tasks
                .iter()
                .map(|t| 1 + children.get(&t.id).map_or(0, Vec::len))
                .sum();
            let collapsed = self.collapsed.contains(&(self.view, key));
            rows.push(Row::Section {
                key,
                title: self.section_title(key),
                count,
                more: match key {
                    SectionKey::Completed => self.older_not_loaded(),
                    _ => 0,
                },
                collapsed,
            });
            if collapsed {
                continue;
            }
            for task in tasks {
                rows.push(Row::Task {
                    id: task.id,
                    depth: 0,
                });
                for child in children.get(&task.id).into_iter().flatten() {
                    rows.push(Row::Task {
                        id: child.id,
                        depth: 1,
                    });
                }
            }
        }
        rows
    }

    pub fn selected_task(&self) -> Option<&Task> {
        match self.selected_row() {
            Some(Row::Task { id, .. }) => self.task(*id),
            _ => None,
        }
    }

    /// Moves the selection by `delta` rows. With none shown, the row that took the place of
    /// the deleted task counts as one step down.
    fn move_selection(&mut self, mut delta: isize, len: usize) {
        if std::mem::take(&mut self.unselected) && delta > 0 {
            delta -= 1;
        }
        if len == 0 {
            self.selected = 0;
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, len as isize - 1) as usize;
    }

    fn switch_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = views.iter().position(|v| *v == self.view).unwrap_or(0) as isize;
        let next = (current + step).rem_euclid(views.len() as isize) as usize;
        self.set_view(views[next])
    }

    /// Moves through the views like a list, stopping at both ends.
    fn step_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = views.iter().position(|v| *v == self.view).unwrap_or(0) as isize;
        let last = views.len() as isize - 1;
        let next = (current + step).clamp(0, last.max(0)) as usize;
        views.get(next).is_some_and(|view| self.set_view(*view))
    }

    /// The project of the view, if it is one that can be deleted.
    fn deletable_project(&self) -> Option<Uuid> {
        match self.view {
            View::Project(id) if Some(id) != self.inbox() => Some(id),
            _ => None,
        }
    }

    /// Opens the input to rename the project of the view, or says why it can't be.
    fn rename_project_key(&mut self) {
        match self.deletable_project() {
            Some(id) => {
                let name = self.project_name(id).into_owned();
                self.mode = Mode::Input(Input::new(InputKind::ProjectName(id), &name));
            }
            None if matches!(self.view, View::Project(_)) => {
                self.set_status(fl!("tui-error-inbox-rename"), true);
            }
            None => {}
        }
    }

    /// Asks to delete the project of the view, or says why it can't be.
    fn delete_project_key(&mut self) -> Option<Command> {
        let project = self.deletable_project();
        if project.is_none() && matches!(self.view, View::Project(_)) {
            self.set_status(fl!("tui-error-inbox-delete"), true);
        }
        project.map(Command::AskDeleteProject)
    }

    /// Forgets a project just deleted, going to the next view, or the previous one if it
    /// was the last. Before the reload, as older completed tasks are loaded for the view.
    pub fn leave_project(&mut self, id: Uuid) {
        if self.home_project == Some(id) {
            self.home_project = None;
        }
        if self.view != View::Project(id) {
            return;
        }
        let views = self.views();
        let at = views.iter().position(|v| *v == self.view).unwrap_or(0);
        let neighbour = views.get(at + 1).or(views.get(at.saturating_sub(1)));
        self.set_view(neighbour.copied().unwrap_or(View::Today));
    }

    /// Shows a view from its first task. Returns whether it is another view.
    fn set_view(&mut self, view: View) -> bool {
        let changed = self.view != view;
        self.view = view;
        // The task moved in it goes out of sight; `close_detail` saves it now.
        self.close_detail();
        self.search_soon();
        self.refresh_rows();
        self.select_first_task();
        changed
    }

    /// The user moved to another place (see `tui::follow`): its project is opened by
    /// [`Self::open_followed`].
    pub fn follow(&mut self, identity: ProjectIdentity) {
        self.followed = Some(identity);
    }

    /// Opens the project of the place followed, if it is one of the projects loaded. It
    /// waits for the data and for whatever is being typed or asked; a place that is no
    /// project leaves the view as it is. The project followed also becomes the home
    /// project: the ▸ marker, `0`, and the project new tasks go to from the global views.
    /// Returns whether there is something to redraw (the view or the home changed), and
    /// what the view change needs.
    pub fn open_followed(&mut self) -> (bool, Option<Command>) {
        if self.load_state != LoadState::Ready || self.mode != Mode::Normal {
            return (false, None);
        }
        let Some(identity) = self.followed.take() else {
            return (false, None);
        };
        let Some(id) = self.project_of(&identity) else {
            return (false, None);
        };
        let home_moved = self.home_project != Some(id);
        self.home_project = Some(id);
        let changed = self.set_view(View::Project(id));
        (changed || home_moved, self.view_changed(changed))
    }

    /// The project loaded with this identity: by its key or one of its aliases, else by
    /// its path on this machine (a project keyed by a path made elsewhere).
    fn project_of(&self, identity: &ProjectIdentity) -> Option<Uuid> {
        let keys = || std::iter::once(&identity.key).chain(&identity.aliases);
        self.projects
            .iter()
            .filter(|p| p.project.kind != ProjectKind::Inbox)
            .find(|p| keys().any(|key| *key == p.project.key))
            .map(|p| p.project.id)
            .or_else(|| {
                let root = nudo_core::config::tilde(&identity.root);
                self.projects
                    .iter()
                    .map(|p| p.project.id)
                    .find(|id| self.paths.get(id) == Some(&root))
            })
    }

    /// What a view change needs: older completed tasks are loaded for the view (one
    /// project, or all of them).
    fn view_changed(&self, changed: bool) -> Option<Command> {
        (changed && self.done == CompletedFilter::All).then_some(Command::Reload)
    }

    fn toggle_section(&mut self, key: SectionKey) {
        let entry = (self.view, key);
        if !self.collapsed.remove(&entry) {
            self.collapsed.insert(entry);
        }
        self.refresh_rows();
    }

    /// Project for a new task: the current project in a project view, else the home
    /// project (the starting directory's, or under `--follow` the one followed last)
    /// whatever row is selected; `None` means the inbox.
    fn target_project(&self) -> Option<Uuid> {
        match self.view {
            View::Project(id) => Some(id),
            _ => self.home_project,
        }
    }

    /// Whether the key must wait for the writes before it, see
    /// [`super::worker::InputQueue`]. Only the keys that end an input or a popup can write there,
    /// and a search is only read. A key that does nothing never waits.
    pub fn key_may_write(&self, key: KeyEvent) -> bool {
        match &self.mode {
            Mode::Normal => keymap::action(key).is_some_and(Action::may_write),
            Mode::Help => false,
            Mode::Input(input) if input.kind == InputKind::Search || input.is_new_line(key) => {
                false
            }
            Mode::Input(input) => key.code == KeyCode::Enter && !input.enter_is_noop(),
            Mode::Pick(_) => key.code == KeyCode::Enter,
            Mode::ConfirmDeleteProject { .. } | Mode::ConfirmDeleteTask { .. } => {
                matches!(key.code, KeyCode::Char('y' | 'Y'))
            }
        }
    }

    /// Whether the key ends the session as things are now.
    pub fn key_quits(&self, key: KeyEvent) -> bool {
        is_interrupt(key)
            || (self.mode == Mode::Normal && keymap::action(key) == Some(Action::Quit))
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<Command> {
        self.selection = None;
        let command = self.dispatch_key(key);
        self.sync_detail();
        command
    }

    fn dispatch_key(&mut self, key: KeyEvent) -> Option<Command> {
        if is_interrupt(key) {
            self.quit = true;
            return None;
        }
        match std::mem::replace(&mut self.mode, Mode::Normal) {
            Mode::Normal => self.normal_key(key),
            Mode::Help => {
                self.help_key(key);
                None
            }
            Mode::ConfirmDeleteProject {
                id,
                name,
                open,
                completed,
            } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => Some(Command::DeleteProject(id)),
                KeyCode::Char('n') | KeyCode::Esc => None,
                _ => {
                    self.mode = Mode::ConfirmDeleteProject {
                        id,
                        name,
                        open,
                        completed,
                    };
                    None
                }
            },
            Mode::ConfirmDeleteTask {
                id,
                title,
                open,
                completed,
            } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => Some(Command::Delete(id)),
                KeyCode::Char('n') | KeyCode::Esc => None,
                _ => {
                    self.mode = Mode::ConfirmDeleteTask {
                        id,
                        title,
                        open,
                        completed,
                    };
                    None
                }
            },
            Mode::Input(input) => self.input_key(input, key),
            Mode::Pick(picker) => self.pick_key(picker, key),
        }
    }

    /// Opens the popup that chooses where a task goes, with the projects in sidebar
    /// order, or says why it cannot move.
    fn start_move(&mut self, task: Task) {
        if task.parent_id.is_some() {
            self.set_status(fl!("tui-error-subtask-move"), true);
            return;
        }
        let targets: Vec<Uuid> = self
            .views()
            .into_iter()
            .filter_map(|view| match view {
                View::Project(id) if id != task.project_id => Some(id),
                _ => None,
            })
            .collect();
        if targets.is_empty() {
            self.set_status(fl!("tui-error-no-other-project"), true);
            return;
        }
        let purpose = Purpose::Move {
            id: task.id,
            title: task.title,
        };
        self.open_picker(purpose, targets);
    }

    /// Opens the popup that jumps to a project: all of them, inbox first.
    fn start_goto(&mut self) {
        let targets: Vec<Uuid> = self
            .views()
            .into_iter()
            .filter_map(|view| match view {
                View::Project(id) => Some(id),
                _ => None,
            })
            .collect();
        self.open_picker(Purpose::Goto, targets);
    }

    fn open_picker(&mut self, purpose: Purpose, targets: Vec<Uuid>) {
        self.move_offset.set(0);
        self.mode = Mode::Pick(Picker {
            purpose,
            targets,
            query: String::new(),
            selected: 0,
        });
    }

    /// Enter chooses, esc cancels, the arrows go through the matches and any other
    /// character is typed into the filter (so `j`, `k` and `q` are text here).
    fn pick_key(&mut self, mut picker: Picker, key: KeyEvent) -> Option<Command> {
        let matches = picker.matches(self);
        let last = matches.len().saturating_sub(1);
        let selected = picker.selected.min(last);
        picker.selected = selected;
        match key.code {
            KeyCode::Esc => return None,
            KeyCode::Enter => {
                if let Some(&target) = matches.get(selected) {
                    return match picker.purpose {
                        Purpose::Move { id, .. } => Some(Command::Move(id, target)),
                        Purpose::Goto => {
                            let changed = self.set_view(View::Project(target));
                            self.view_changed(changed)
                        }
                    };
                }
            }
            KeyCode::Down => picker.selected = (selected + 1).min(last),
            KeyCode::Up => picker.selected = selected.saturating_sub(1),
            KeyCode::PageDown => picker.selected = (selected + 10).min(last),
            KeyCode::PageUp => picker.selected = selected.saturating_sub(10),
            KeyCode::Home => picker.selected = 0,
            KeyCode::End => picker.selected = last,
            KeyCode::Backspace => {
                picker.query.pop();
                picker.selected = 0;
                self.move_offset.set(0);
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                picker.query.push(c);
                picker.selected = 0;
                self.move_offset.set(0);
            }
            _ => {}
        }
        self.mode = Mode::Pick(picker);
        None
    }

    /// While the help does not fit, the keys that move scroll it; any other key leaves
    /// the mode closed, as `dispatch_key` left it.
    fn help_key(&mut self, key: KeyEvent) {
        let (line, last) = (self.help_offset.get(), self.help_last.get());
        if last == 0 {
            return;
        }
        let line = match keymap::action(key) {
            Some(Action::MoveDown) => line + 1,
            Some(Action::MoveUp) => line.saturating_sub(1),
            Some(Action::PageDown) => line + 10,
            Some(Action::PageUp) => line.saturating_sub(10),
            Some(Action::Top) => 0,
            Some(Action::Bottom) => last,
            _ => return,
        };
        self.help_offset.set(line.min(last));
        self.mode = Mode::Help;
    }

    /// A click or the wheel, against the panels of the last frame. Only with nothing
    /// open over the panels. `now` is when the event arrived, to tell a double click.
    pub fn handle_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Command> {
        if self.mode != Mode::Normal {
            return None;
        }
        let command = self.dispatch_mouse(event, now);
        self.sync_detail();
        command
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one body for every click, drag and wheel on every panel; per-panel update handlers in #415"
    )]
    fn dispatch_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Command> {
        let at = Position::new(event.column, event.row);
        let map = self.frame_map.borrow().clone();
        let in_sidebar = map.sidebar.as_ref().is_some_and(|s| s.area.contains(at));
        let in_list = map.list.as_ref().is_some_and(|l| l.area.contains(at));
        let in_detail = map.detail.is_some_and(|d| d.contains(at));
        match event.kind {
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                let down = event.kind == MouseEventKind::ScrollDown;
                if in_sidebar {
                    // It scrolls, leaving the view as it is.
                    let offset = self.sidebar_offset.get();
                    let offset = if down {
                        offset + 1
                    } else {
                        offset.saturating_sub(1)
                    };
                    self.sidebar_offset.set(offset);
                    return None;
                }
                // The arrow keys of the panel under the pointer, which keeps the focus.
                let panel = if in_list {
                    Focus::List
                } else if in_detail {
                    Focus::Detail
                } else {
                    return None;
                };
                let code = if down { KeyCode::Down } else { KeyCode::Up };
                let focus = std::mem::replace(&mut self.focus, panel);
                let command = self.dispatch_key(KeyEvent::from(code));
                if self.focus == panel {
                    self.focus = focus;
                }
                command
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.selection = None;
                // Only a click on a row of the list keeps it, below.
                let last_click = self.last_click.take();
                self.status = None;
                self.select_when_found = None;
                if let Some((_, nav)) = map.nav.filter(|(area, _)| area.contains(at)) {
                    match nav {
                        Nav::Sidebar => self.toggle_sidebar(),
                        Nav::List => self.focus = Focus::List,
                    }
                    return None;
                }
                if let Some(sidebar) = map.sidebar.filter(|_| in_sidebar) {
                    self.focus = Focus::Sidebar;
                    let view = sidebar.line_at(at)?;
                    // Over the whole width, choosing a view goes back to its tasks; the
                    // current one too, so that a click always leads out.
                    if !self.sidebar_fits {
                        self.focus = Focus::List;
                    }
                    if view == self.view {
                        return None;
                    }
                    let changed = self.set_view(view);
                    return self.view_changed(changed);
                }
                if let Some(list) = map.list.filter(|_| in_list) {
                    self.focus = Focus::List;
                    let i = list.line_at(at).filter(|i| *i < self.rows.len())?;
                    self.select_row(i);
                    let row = self.rows[i].id();
                    let double = last_click.is_some_and(|(at, last)| {
                        last == row && now.saturating_duration_since(at) < DOUBLE_CLICK
                    });
                    match self.rows[i] {
                        // A double click on a header folds or unfolds its section, as
                        // `space` does; a third click starts over.
                        Row::Section { key, .. } => {
                            if double {
                                self.toggle_section(key);
                                return None;
                            }
                        }
                        Row::Task { .. } => {
                            if map.beside {
                                self.open_detail();
                            } else if double {
                                // Without room for both, the detail takes the list's
                                // place, so one click only selects and a double click
                                // opens. A third click starts over.
                                self.focus_detail();
                                return None;
                            }
                        }
                    }
                    self.last_click = Some((now, row));
                    return None;
                }
                if in_detail && self.detail.is_some() {
                    self.focus = Focus::Detail;
                    // Where a drag would start selecting text.
                    if let Some((text, point)) = map
                        .detail_text
                        .as_ref()
                        .filter(|text| text.inner.contains(at))
                        .and_then(|text| Some((text, self.detail_point(text, at)?)))
                    {
                        self.selection = Some(Selection {
                            task: text.task,
                            width: text.inner.width,
                            anchor: point,
                            head: point,
                            dragged: false,
                            held: true,
                        });
                    }
                }
                None
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                let text = map.detail_text.as_ref()?;
                let selection = self.selection.filter(|s| s.held && s.task == text.task)?;
                let head = self.detail_point(text, at)?;
                self.selection = Some(Selection {
                    head,
                    dragged: true,
                    ..selection
                });
                None
            }
            MouseEventKind::Up(MouseButton::Left) => {
                let selection = self.selection.take().filter(|s| s.held)?;
                let text = map
                    .detail_text
                    .as_ref()
                    .filter(|t| t.task == selection.task)?;
                if !selection.dragged {
                    return None;
                }
                let (start, end) = selection.range();
                let copied = text.copy(start, end);
                if copied.is_empty() {
                    return None;
                }
                self.selection = Some(Selection {
                    held: false,
                    ..selection
                });
                self.clipboard = Some(copied);
                self.set_status(fl!("tui-copied"), false);
                None
            }
            _ => None,
        }
    }

    /// The cell of the detail's text under the pointer. Past the top or the bottom of
    /// the detail it scrolls a row that way, and stands for the start or the end of the
    /// row that comes into view, so that dragging out of the detail keeps selecting.
    fn detail_point(&self, text: &DetailText, at: Position) -> Option<Point> {
        let scroll = self.detail_scroll()?;
        let inner = text.inner;
        if inner.is_empty() {
            return None;
        }
        let bottom = inner.bottom() - 1;
        let (y, col) = if at.y < inner.y {
            scroll.set(scroll.get().saturating_sub(1));
            (inner.y, 0)
        } else if at.y > bottom {
            scroll.set((scroll.get() + 1).min(text.last));
            (bottom, usize::MAX)
        } else {
            let x = at.x.clamp(inner.x, inner.right() - 1);
            (at.y, usize::from(x - inner.x))
        };
        let row = (scroll.get() + usize::from(y - inner.y)).min(text.rows.len().saturating_sub(1));
        Some(Point { row, col })
    }

    /// The text selected in the detail, while it shows `task` at `width` columns.
    pub fn detail_selection(&self, task: Uuid, width: u16) -> Option<&Selection> {
        self.selection
            .as_ref()
            .filter(|s| s.task == task && s.width == width && s.dragged)
    }

    /// Text waiting to be put on the clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }

    /// Pasted text only means something in an input.
    pub fn handle_paste(&mut self, text: &str) {
        let Mode::Input(input) = &mut self.mode else {
            return;
        };
        let before = input.text.clone();
        input.paste(text);
        if input.kind == InputKind::Search && input.text != before {
            let filter = input.text.clone();
            self.search_typed(filter);
        }
    }

    fn input_key(&mut self, mut input: Input, key: KeyEvent) -> Option<Command> {
        match key.code {
            KeyCode::Esc => {
                if input.kind == InputKind::Search {
                    self.set_filter(String::new());
                }
                None
            }
            KeyCode::Enter if input.is_new_line(key) => {
                input.insert("\n");
                self.mode = Mode::Input(input);
                None
            }
            // Kept open, so that the text is not lost.
            KeyCode::Enter if input.title_over_limit() => {
                self.mode = Mode::Input(input);
                None
            }
            KeyCode::Enter => {
                // Only the end of the notes is trimmed: indentation and inner blank lines
                // are Markdown.
                let text = match input.kind {
                    InputKind::Notes(_) => input.text.trim_end().to_string(),
                    _ => input.text.trim().to_string(),
                };
                match input.kind {
                    InputKind::Search => None,
                    InputKind::Add { .. } | InputKind::Title(_) | InputKind::ProjectName(_)
                        if text.is_empty() =>
                    {
                        None
                    }
                    InputKind::Add {
                        project,
                        parent,
                        due_today,
                    } => {
                        // Kept open here: it closes (or, for a subtask, empties) once the
                        // command goes out (`take_added`), and a failure brings the text
                        // back (`restore_added`).
                        let command = match split_due(&text, self.today) {
                            Ok((title, _)) if title.is_empty() => {
                                self.set_status(fl!("tui-error-title-empty"), true);
                                None
                            }
                            Ok((title, due)) => Some(Command::Add {
                                project,
                                parent,
                                title,
                                due_today,
                                due,
                            }),
                            Err(e) => {
                                self.set_status(crate::error::Error::from(e).localized(), true);
                                None
                            }
                        };
                        self.mode = Mode::Input(input);
                        command
                    }
                    InputKind::Title(id) => Some(Command::SetTitle(id, text)),
                    InputKind::Due(id) => Some(Command::SetDue(id, text)),
                    InputKind::Notes(id) => Some(Command::SetNotes(id, text)),
                    InputKind::ProjectName(id) => Some(Command::RenameProject(id, text)),
                }
            }
            // While searching, the arrows (and a mouse wheel) move through the results.
            KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown
                if input.kind == InputKind::Search =>
            {
                let delta = match key.code {
                    KeyCode::Up => -1,
                    KeyCode::Down => 1,
                    KeyCode::PageUp => -10,
                    _ => 10,
                };
                let len = self.rows.len();
                self.move_selection(delta, len);
                self.mode = Mode::Input(input);
                None
            }
            _ => {
                let before = input.text.clone();
                input.edit(key);
                if input.kind == InputKind::Search && input.text != before {
                    self.search_typed(input.text.clone());
                }
                self.mode = Mode::Input(input);
                None
            }
        }
    }

    fn normal_key(&mut self, key: KeyEvent) -> Option<Command> {
        let action = keymap::action(key);
        match self.normal_key_command(action) {
            None if action.is_some_and(Action::moves) => self.load_more_near_the_end(),
            command => command,
        }
    }

    /// Asks for the next page of completed tasks when the selection gets close to the
    /// end of the list and the server has more.
    fn load_more_near_the_end(&mut self) -> Option<Command> {
        if self.older_page_asked || !self.near_the_end() {
            return None;
        }
        self.older_limit += DONE_PAGE;
        self.older_page_asked = true;
        Some(Command::Reload)
    }

    /// A reload ended, well or not: the next key near the end may ask for a page.
    pub fn older_page_ended(&mut self) {
        self.older_page_asked = false;
    }

    /// Whether the selection is close enough to the end of the list to load the next
    /// page of completed tasks, if there is one.
    fn near_the_end(&self) -> bool {
        self.done == CompletedFilter::All
            && !self.search_active()
            && self.older_not_loaded() > 0
            && self.selected + LOAD_AHEAD >= self.rows.len()
    }

    fn normal_key_command(&mut self, action: Option<Action>) -> Option<Command> {
        self.status = None;
        self.select_when_found = None;
        let action = action?;
        // Rows are cached: a mouse wheel sends keys by the hundred.
        let row = self.selected_row().cloned();
        let task = match &row {
            Some(Row::Task { id, .. }) => self.task(*id).cloned(),
            _ => None,
        };
        let len = self.rows.len();

        match self.focus {
            Focus::Sidebar => self.sidebar_key(action, row, task, len),
            Focus::Detail => match self.open_task().cloned() {
                Some(open) => self.open_task_key(action, open, len),
                None => self.list_key(action, row, task, len),
            },
            Focus::List => self.list_key(action, row, task, len),
        }
    }

    /// A key in the sidebar: the arrows go through the views, and edit and delete act on
    /// the project. Other keys for a task do nothing, as the selected one is not what the user
    /// is looking at here.
    fn sidebar_key(
        &mut self,
        action: Action,
        row: Option<Row>,
        task: Option<Task>,
        len: usize,
    ) -> Option<Command> {
        match action {
            Action::MoveDown | Action::MoveUp => {
                let step = if action == Action::MoveDown { 1 } else { -1 };
                let changed = self.step_view(step);
                self.view_changed(changed)
            }
            Action::FocusRight | Action::Back => {
                self.focus = Focus::List;
                None
            }
            Action::FocusLeft
            | Action::PageDown
            | Action::PageUp
            | Action::Top
            | Action::Bottom => None,
            Action::Delete => self.delete_project_key(),
            Action::EditTitle => {
                self.rename_project_key();
                None
            }
            _ if action.on_subtask() => None,
            _ => self.list_key(action, row, task, len),
        }
    }

    /// A key in the open task: the arrows go through its subtasks, then scroll it (a
    /// mouse wheel arrives as arrow keys).
    fn open_task_key(&mut self, action: Action, open: Task, len: usize) -> Option<Command> {
        let detail = self.detail.as_ref()?;
        let (line, cursor) = (detail.scroll.get(), detail.subtask);
        let subtasks: Vec<Uuid> = self.subtasks(open.id).iter().map(|t| t.id).collect();
        let at = cursor.and_then(|c| subtasks.iter().position(|s| *s == c));
        let scroll = |line: usize| detail.scroll.set(line);
        match action {
            Action::MoveDown => match at {
                None if !subtasks.is_empty() => self.highlight_subtask(Some(subtasks[0])),
                Some(i) if i + 1 < subtasks.len() => self.highlight_subtask(Some(subtasks[i + 1])),
                _ => scroll(line.saturating_add(1)),
            },
            Action::MoveUp => match at {
                _ if line > 0 => scroll(line - 1),
                Some(0) => self.highlight_subtask(None),
                Some(i) => self.highlight_subtask(Some(subtasks[i - 1])),
                None => {}
            },
            Action::PageDown => scroll(line.saturating_add(10)),
            Action::PageUp => scroll(line.saturating_sub(10)),
            Action::Top => {
                scroll(0);
                self.highlight_subtask(None);
            }
            Action::Bottom => scroll(usize::MAX / 2),
            Action::FocusLeft => match self.parent_in_view() {
                Some(parent) => {
                    self.select_task(parent);
                    self.open_detail();
                    self.highlight_subtask(Some(open.id));
                }
                None => self.focus = Focus::List,
            },
            Action::FocusRight => self.open_highlighted_subtask(),
            _ => return self.detail_key(action, open, len),
        }
        None
    }

    /// A key in the open task: with a subtask highlighted, it acts on the subtask.
    fn detail_key(&mut self, action: Action, open: Task, len: usize) -> Option<Command> {
        let Some(sub) = self.detail_subtask().cloned() else {
            return self.list_key(action, None, Some(open), len);
        };
        let target = if action.on_subtask() { sub } else { open };
        self.list_key(action, None, Some(target), len)
    }

    fn open_highlighted_subtask(&mut self) {
        let Some(id) = self.detail_subtask().map(|t| t.id) else {
            return;
        };
        self.select_task(id);
        if self.selected_task().is_none_or(|t| t.id != id) {
            self.set_status(fl!("tui-error-subtask-not-in-view"), true);
        } else {
            self.open_detail();
        }
    }

    /// `J`/`K`: puts the task next to its neighbour in the direction, if the list shows its
    /// order. The server places it among all its siblings, so hidden ones stay where they were.
    fn reorder_key(&mut self, task: &Task, down: bool) -> Option<Command> {
        if task.is_completed() {
            self.set_status(fl!("tui-error-completed-no-order"), true);
            return None;
        }
        // The results go by ranking. Only the subtasks listed in the open task show
        // their order, so only they can move.
        let in_detail =
            self.focus == Focus::Detail && self.detail_subtask().is_some_and(|t| t.id == task.id);
        if self.searched() && !in_detail {
            self.set_status(fl!("tui-error-order-in-search"), true);
            return None;
        }
        // Whether the list shows this task's siblings against their position.
        let mut reversed = false;
        let neighbour = match task.parent_id {
            // The order of subtasks always comes from their position under the parent.
            Some(parent) => {
                let open: Vec<Uuid> = self
                    .subtasks(parent)
                    .into_iter()
                    .filter(|t| !t.is_completed())
                    .map(|t| t.id)
                    .collect();
                let at = open.iter().position(|id| *id == task.id)?;
                neighbour_in(&open, at, down)
            }
            None => {
                if !matches!(self.view, View::Project(_)) {
                    self.set_status(fl!("tui-error-order-in-project"), true);
                    return None;
                }
                let at = self
                    .rows
                    .iter()
                    .position(|r| matches!(r, Row::Task { id, .. } if *id == task.id))?;
                let section = self.rows[..at].iter().rev().find_map(|r| match r {
                    Row::Section { key, .. } => Some(*key),
                    _ => None,
                });
                if matches!(section, Some(SectionKey::Overdue | SectionKey::Upcoming)) {
                    self.set_status(fl!("tui-error-order-by-due"), true);
                    return None;
                }
                reversed = section == Some(SectionKey::NoDate);
                // The top-level tasks of the section, in order.
                let mut siblings = Vec::new();
                let mut mine = 0;
                for (i, row) in self.rows.iter().enumerate() {
                    match row {
                        Row::Section { .. } if i < at => siblings.clear(),
                        Row::Section { .. } => break,
                        Row::Task { id, depth: 0 } => {
                            if i == at {
                                mine = siblings.len();
                            }
                            siblings.push(*id);
                        }
                        Row::Task { .. } => {}
                    }
                }
                neighbour_in(&siblings, mine, down)
            }
        };
        let neighbour = neighbour?;
        let anchor = if down != reversed {
            Anchor::After(neighbour)
        } else {
            Anchor::Before(neighbour)
        };
        self.reorder_locally(task.id, anchor, Instant::now());
        None
    }

    /// Moves the task on screen at once; the server is told once the presses stop, see
    /// [`Self::reorder_due`].
    fn reorder_locally(&mut self, id: Uuid, anchor: Anchor, now: Instant) {
        // A press on another task ends the burst of the one before.
        self.flush_reorders(now);
        let saved = self.saved_place(id);
        if !self.move_in_data(id, anchor) {
            return;
        }
        let at = now + REORDER_DEBOUNCE;
        match self.reorders.last_mut() {
            Some(last) if last.id == id => {
                last.anchor = anchor;
                last.at = at;
            }
            _ => self.reorders.push(PendingReorder {
                id,
                anchor,
                saved,
                at,
            }),
        }
        self.refresh_rows();
        self.select_moved(id);
    }

    /// Where the task is now, as an anchor: after the sibling before it, or before the
    /// one after it. `None` when it has no sibling loaded.
    fn saved_place(&self, id: Uuid) -> Option<Anchor> {
        [&self.tasks, &self.found_subtasks]
            .into_iter()
            .find_map(|tasks| place_in(tasks, id))
    }

    /// Puts the task right next to the anchor wherever both are loaded, as the server
    /// will. Returns whether it could; the rows are left for the caller to rebuild.
    fn move_in_data(&mut self, id: Uuid, anchor: Anchor) -> bool {
        let loaded = move_in(&mut self.tasks, id, anchor);
        move_in(&mut self.found_subtasks, id, anchor) || loaded
    }

    /// Moves made with `J`/`K` that are not saved yet stay on screen over fresh data.
    /// One whose task or anchor is gone, or no longer a sibling, is dropped: the server
    /// has changed under it.
    fn reapply_reorders(&mut self) {
        let mut reorders = std::mem::take(&mut self.reorders);
        reorders.retain(|r| self.move_in_data(r.id, r.anchor));
        self.reorders = reorders;
    }

    /// Makes the moves not saved yet due now, before something that needs them on the
    /// server or takes them out of sight.
    pub fn flush_reorders(&mut self, now: Instant) {
        for reorder in &mut self.reorders {
            reorder.at = reorder.at.min(now);
        }
    }

    /// Whether a move made with `J`/`K` has yet to go to the server.
    pub fn reorder_pending(&self) -> bool {
        !self.reorders.is_empty()
    }

    /// The write of the move made with `J`/`K` that is due at `now`, the oldest first.
    /// It is on its way from here on; see [`Self::take_reorder_sent`].
    pub fn reorder_due(&mut self, now: Instant) -> Option<Command> {
        let first = self.reorders.first().filter(|r| r.at <= now)?;
        let PendingReorder {
            id, anchor, saved, ..
        } = *first;
        self.reorders.remove(0);
        self.reorder_sent = Some((id, saved));
        Some(Command::Reorder(id, anchor))
    }

    /// How long until a move made with `J`/`K` is due; see [`super::worker::Worker::reorder_wait`].
    pub fn reorder_wait(&self, now: Instant) -> Option<Duration> {
        let first = self.reorders.first()?;
        Some(first.at.saturating_duration_since(now))
    }

    /// The task of the move just taken by [`Self::reorder_due`], and where it was before.
    pub fn take_reorder_sent(&mut self) -> Option<(Uuid, Option<Anchor>)> {
        self.reorder_sent.take()
    }

    /// Drops the moves not saved yet, newest first, putting each task back where it was.
    /// Returns whether there were any.
    pub fn drop_reorders(&mut self) -> bool {
        let reorders = std::mem::take(&mut self.reorders);
        for reorder in reorders.iter().rev() {
            if let Some(anchor) = reorder.saved {
                self.move_in_data(reorder.id, anchor);
            }
        }
        if !reorders.is_empty() {
            self.refresh_rows();
        }
        !reorders.is_empty()
    }

    /// A move failed: the task goes back to where it was, and the moves of it made since,
    /// which counted on that one, are dropped.
    pub fn revert_reorder(&mut self, id: Uuid, saved: Option<Anchor>) {
        self.reorders.retain(|r| r.id != id);
        if let Some(anchor) = saved
            && self.move_in_data(id, anchor)
        {
            self.refresh_rows();
        }
    }

    /// Shows a task just moved: the highlighted subtask when the open task has the keys,
    /// otherwise its row.
    pub fn select_moved(&mut self, id: Uuid) {
        let parent = self.task(id).and_then(|t| t.parent_id);
        if self.focus == Focus::Detail
            && parent.is_some()
            && parent == self.detail.as_ref().map(|d| d.task)
        {
            self.highlight_subtask(Some(id));
        } else {
            self.select_written(id);
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one match over every list key; per-focus update handlers in #415"
    )]
    fn list_key(
        &mut self,
        action: Action,
        row: Option<Row>,
        task: Option<Task>,
        len: usize,
    ) -> Option<Command> {
        match action {
            Action::Quit => self.quit = true,
            Action::Back => {
                if self.detail.is_some() {
                    self.close_detail();
                } else {
                    self.set_filter(String::new());
                }
            }
            Action::MoveDown => self.move_selection(1, len),
            Action::MoveUp => self.move_selection(-1, len),
            Action::PageDown => self.move_selection(10, len),
            Action::PageUp => self.move_selection(-10, len),
            Action::Top => self.select_row(0),
            Action::Bottom => self.move_selection(isize::MAX / 2, len),
            Action::NextView
            | Action::PrevView
            | Action::ViewToday
            | Action::ViewUpcoming
            | Action::ViewAll
            | Action::ViewInbox
            | Action::ViewHome => {
                let changed = match action {
                    Action::NextView => self.switch_view(1),
                    Action::PrevView => self.switch_view(-1),
                    Action::ViewToday => self.set_view(View::Today),
                    Action::ViewUpcoming => self.set_view(View::Upcoming),
                    Action::ViewAll => self.set_view(View::All),
                    Action::ViewInbox => self
                        .inbox()
                        .is_some_and(|inbox| self.set_view(View::Project(inbox))),
                    _ => self
                        .home_project
                        .is_some_and(|home| self.set_view(View::Project(home))),
                };
                return self.view_changed(changed);
            }
            Action::ToggleDone => match (row, task) {
                (Some(Row::Section { key: section, .. }), _) => self.toggle_section(section),
                (_, Some(task)) => return Some(Command::SetDone(task.id, !task.is_completed())),
                _ => {}
            },
            // In the open task, a subtask; one level only, so a subtask gets a sibling.
            Action::Add => {
                let kind = match task.filter(|_| self.focus == Focus::Detail) {
                    Some(task) => InputKind::Add {
                        project: Some(task.project_id),
                        parent: Some(task.parent_id.unwrap_or(task.id)),
                        due_today: false,
                    },
                    None => InputKind::Add {
                        project: self.target_project(),
                        parent: None,
                        due_today: self.view == View::Today,
                    },
                };
                self.mode = Mode::Input(Input::new(kind, ""));
            }
            Action::EditTitle => {
                if let Some(task) = task {
                    self.mode = Mode::Input(Input::new(InputKind::Title(task.id), &task.title));
                }
            }
            Action::EditDue => {
                if let Some(task) = task {
                    let current = task.due_date.map(|d| d.to_string()).unwrap_or_default();
                    self.mode = Mode::Input(Input::new(InputKind::Due(task.id), &current));
                }
            }
            // Notes that already span lines were written in an editor, and an inline
            // input would be a poor place to change them.
            Action::DueToday => {
                if let Some(task) = task.filter(|t| t.due_date != Some(self.today)) {
                    return Some(Command::SetDueDate(task.id, self.today));
                }
            }
            Action::PostponeDue => {
                if let Some(task) = task {
                    // From the later of the due date and today, so an overdue task
                    // goes to tomorrow rather than to another past date.
                    let base = task.due_date.map_or(self.today, |d| d.max(self.today));
                    if let Some(date) = base.succ_opt() {
                        return Some(Command::SetDueDate(task.id, date));
                    }
                }
            }
            Action::EditNotes => {
                if let Some(task) = task {
                    if task.notes_md.contains(['\n', '\r']) {
                        return Some(Command::EditNotes(task.id));
                    }
                    self.mode = Mode::Input(Input::new(InputKind::Notes(task.id), &task.notes_md));
                }
            }
            Action::EditNotesExternal => {
                if let Some(task) = task {
                    return Some(Command::EditNotes(task.id));
                }
            }
            Action::Move => {
                if let Some(task) = task {
                    self.start_move(task);
                }
            }
            Action::Goto => self.start_goto(),
            // Always asked first; once deleted, `u` still brings the task back.
            Action::Delete => {
                if let Some(task) = task {
                    // A subtask has none of its own: there is nothing to count.
                    if task.parent_id.is_some() {
                        self.mode = Mode::ConfirmDeleteTask {
                            id: task.id,
                            title: task.title,
                            open: 0,
                            completed: 0,
                        };
                    } else {
                        return Some(Command::AskDeleteTask(task.id));
                    }
                }
            }
            Action::ReorderDown | Action::ReorderUp => {
                if let Some(task) = task {
                    return self.reorder_key(&task, action == Action::ReorderDown);
                }
            }
            Action::Undo => {
                if self.undo.is_empty() {
                    self.set_status(fl!("tui-nothing-to-undo"), false);
                } else {
                    return Some(Command::Undo);
                }
            }
            // Only "all" needs the server: the other ways filter the loaded tasks.
            Action::CycleDone => {
                if self.cycle_done() && self.done == CompletedFilter::All {
                    return Some(Command::Reload);
                }
            }
            Action::Search => {
                self.mode = Mode::Input(Input::new(InputKind::Search, &self.filter));
            }
            Action::Reload => return Some(Command::Reload),
            Action::ToggleSidebar => self.toggle_sidebar(),
            Action::Help => {
                self.help_offset.set(0);
                self.mode = Mode::Help;
            }
            Action::FocusLeft => {
                // Too narrow for its column, it takes the whole width, which leaves the
                // saved choice as it is.
                if self.sidebar_fits {
                    self.sidebar = true;
                }
                self.focus = Focus::Sidebar;
            }
            Action::FocusRight => self.focus_detail(),
        }
        None
    }

    /// What `b` does: shows or hides the sidebar's column, or, too narrow for it, shows
    /// the sidebar over the whole width or goes back from it to the list.
    fn toggle_sidebar(&mut self) {
        if !self.sidebar_fits {
            self.focus = match self.focus {
                Focus::Sidebar => Focus::List,
                _ => Focus::Sidebar,
            };
            return;
        }
        self.sidebar = !self.sidebar;
        if !self.sidebar && self.focus == Focus::Sidebar {
            self.focus = Focus::List;
        }
    }
}

/// Where the task is among its siblings in `tasks`: after the one before it, or before
/// the one after it.
fn place_in(tasks: &[Task], id: Uuid) -> Option<Anchor> {
    let at = tasks.iter().position(|t| t.id == id)?;
    let sibling = |t: &&Task| same_siblings(t, &tasks[at]);
    tasks[..at]
        .iter()
        .rev()
        .find(sibling)
        .map(|t| Anchor::After(t.id))
        .or_else(|| {
            tasks[at + 1..]
                .iter()
                .find(sibling)
                .map(|t| Anchor::Before(t.id))
        })
}

/// Whether the server orders the two tasks among the same siblings.
fn same_siblings(a: &Task, b: &Task) -> bool {
    a.project_id == b.project_id && a.parent_id == b.parent_id
}

/// Puts the task right next to its sibling in `tasks`, as the server does with the same
/// anchor. Returns whether both are there.
fn move_in(tasks: &mut Vec<Task>, id: Uuid, anchor: Anchor) -> bool {
    let (Anchor::After(neighbour) | Anchor::Before(neighbour)) = anchor;
    let Some(from) = tasks.iter().position(|t| t.id == id) else {
        return false;
    };
    let Some(to) = tasks.iter().position(|t| t.id == neighbour) else {
        return false;
    };
    if id == neighbour || !same_siblings(&tasks[from], &tasks[to]) {
        return false;
    }
    let task = tasks.remove(from);
    let to = tasks
        .iter()
        .position(|t| t.id == neighbour)
        .expect("still there");
    let at = match anchor {
        Anchor::After(_) => to + 1,
        Anchor::Before(_) => to,
    };
    tasks.insert(at, task);
    true
}

/// The item next to `at` in the direction, or none at the edge.
fn neighbour_in(items: &[Uuid], at: usize, down: bool) -> Option<Uuid> {
    let next = if down {
        at.checked_add(1)?
    } else {
        at.checked_sub(1)?
    };
    items.get(next).copied()
}

/// Lowercase without accents, for forgiving search.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Byte offset of the trailing `@date` word in the text typed to add a task. Only a
/// last word that starts with `@` and has something after it counts; anything else,
/// including a lone `@` or an `@` inside a word like `a@b.com`, belongs to the title.
fn due_suffix_start(text: &str) -> Option<usize> {
    at_word_start(text).filter(|&start| text.trim_end().len() > start + 1)
}

/// Byte offset of the last word if it starts with `@`, a lone `@` included.
fn at_word_start(text: &str) -> Option<usize> {
    let text = text.trim_end();
    let start = text
        .char_indices()
        .rfind(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    text[start..].starts_with('@').then_some(start)
}

/// Splits a trailing `@date` word (see `due_suffix_start`) off the text typed to add a
/// task.
fn split_due(text: &str, today: NaiveDate) -> nudo_core::Result<(String, Option<NaiveDate>)> {
    let text = text.trim();
    match due_suffix_start(text) {
        Some(start) => {
            let due = nudo_core::due::parse_due(&text[start + 1..], today)?;
            Ok((text[..start].trim().to_string(), Some(due)))
        }
        None => Ok((text.to_string(), None)),
    }
}

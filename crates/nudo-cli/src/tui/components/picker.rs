//! The popup that chooses a destination by typing part of its name: the candidates with the
//! names shown, what is typed, the selection, and the rows scrolled to keep it in view. A
//! destination is a project, a parent task or the top level ([`Destination`]). It knows nothing
//! of `App`: `App` hands it the names when it opens it and again when they change, and
//! decides what choosing one does.

use nudo_core::model::{ProjectId, StageId, TaskId, short_id};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use super::Outcome;
use super::panel::{PAD, Panel, PanelAreas};
use crate::tui::shared::factory_layout::FactoryLayout;
use crate::tui::shared::keymap::PAGE_LINES;
use crate::tui::shared::text::{to_u16, truncate, wrap};
use crate::tui::shared::theme::Theme;

/// Rows the popup that previews needs above the sample; with fewer it covers the screen.
const MIN_PREVIEW_POPUP: u16 = 8;

/// Where the picker can send a task. The variants are in the order the popup lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// Out of its parent, to the top level of its project.
    TopLevel,
    /// Under this task, as a subtask.
    Parent(TaskId),
    /// To this project.
    Project(ProjectId),
    /// The task the chosen one depends on, which is no place to move to.
    Task(TaskId),
    /// Another stage of the project, or none: where the tasks of a stage that is deleted go.
    Stage(Option<StageId>),
    /// The theme at this place of the Settings tab's themes, which has no place to go to:
    /// choosing it sets it.
    Theme(usize),
    /// This layout of the factory view, which has no place to go to either.
    FactoryLayout(FactoryLayout),
}

impl Destination {
    /// The group the popup lists it in: while typing, the matches keep these together.
    fn group(self) -> u8 {
        match self {
            Self::TopLevel => 0,
            Self::Parent(_) => 1,
            Self::Project(_) => 2,
            Self::Task(_) => 3,
            Self::Stage(_) => 4,
            Self::Theme(_) => 5,
            Self::FactoryLayout(_) => 6,
        }
    }
}

/// What choosing a destination in the picker does.
#[derive(Debug, Clone, PartialEq)]
pub enum Purpose {
    /// Move the task to the destination.
    Move { id: TaskId, title: String },
    /// Move the tasks of a range, together, to the destination.
    MoveMany { ids: Vec<TaskId> },
    /// Make the task depend on the task chosen.
    DependOn { id: TaskId, title: String },
    /// Move the open tasks of the stage being deleted to the stage chosen, or to none, and
    /// delete it.
    StageTasks {
        project: ProjectId,
        stage: StageId,
        /// The name the stage is shown by.
        name: String,
    },
    /// Set the theme chosen, which is applied as the selection moves and put back on
    /// `Esc`.
    Theme,
    /// Set the layout of the factory view chosen.
    FactoryLayout,
}

/// A candidate with the text it shows and that text folded, both worked out when the
/// picker is made or renamed, not on every key and frame.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    target: Destination,
    shown: String,
    folded: String,
}

/// The popup that chooses a destination: the candidates in the order to list them, with
/// the name of each, and `query` narrows them down.
#[derive(Debug, Clone, PartialEq)]
pub struct Picker {
    purpose: Purpose,
    entries: Vec<Entry>,
    query: String,
    /// The candidates that match the query, as [`Picker::matches`] says; worked out again
    /// only when the query or a name changes.
    matched: Vec<(Destination, String)>,
    /// Position of the selection among the matches. It can be past the last one when
    /// fewer match after a rename; every use clamps it.
    selected: usize,
    /// First visible row, kept between frames so that moving the selection does not
    /// scroll until it reaches an edge. Each frame settles it, and [`Picker::drawn`]
    /// keeps that.
    scroll: usize,
    /// A dimmed line under the list that explains something about it. It is no row: it is
    /// never selected nor matched against the query.
    note: Option<String>,
}

impl Entry {
    /// The entry of a target named `name`: for a move, its name after a short prefix that
    /// tells a task from a project; the query is matched against all of it.
    fn new(purpose: &Purpose, target: Destination, name: &str) -> Self {
        let shown = match (purpose, target) {
            (Purpose::Move { .. } | Purpose::MoveMany { .. }, Destination::Parent(_)) => {
                fl!("tui-picker-parent", title = name)
            }
            (Purpose::Move { .. } | Purpose::MoveMany { .. }, Destination::Project(_)) => {
                fl!("tui-picker-project", name = name)
            }
            (Purpose::DependOn { .. }, Destination::Task(id)) => {
                format!("{} {name}", short_id(&id))
            }
            _ => name.to_string(),
        };
        Self {
            target,
            folded: fold(&shown),
            shown,
        }
    }
}

impl Picker {
    /// A picker over `targets` (destinations and names, in the order to list them), with
    /// nothing typed and the first one selected.
    pub fn new(purpose: Purpose, targets: Vec<(Destination, String)>) -> Self {
        let entries = targets
            .into_iter()
            .map(|(target, name)| Entry::new(&purpose, target, &name))
            .collect();
        let mut picker = Self {
            purpose,
            entries,
            query: String::new(),
            matched: Vec::new(),
            selected: 0,
            scroll: 0,
            note: None,
        };
        picker.rematch();
        picker
    }

    /// The picker with `note` under its list, outside the selection and the filter.
    pub fn with_note(mut self, note: String) -> Self {
        self.note = Some(note);
        self
    }

    pub fn purpose(&self) -> &Purpose {
        &self.purpose
    }

    /// Whether it previews what it chooses on the screen behind it, which it leaves lit.
    pub fn previews(&self) -> bool {
        self.purpose == Purpose::Theme
    }

    /// Where it is drawn on `screen`: the popup that previews a theme stays above `sample`,
    /// where the theme is shown, to leave it in sight, as far as there are
    /// [`MIN_PREVIEW_POPUP`] rows for it; any other takes the whole screen.
    pub fn room(&self, screen: Rect, sample: Option<Rect>) -> Rect {
        match sample.filter(|_| self.previews()) {
            Some(below) if below.y.saturating_sub(screen.y) >= MIN_PREVIEW_POPUP => Rect {
                height: below.y.saturating_sub(screen.y),
                ..screen
            },
            _ => screen,
        }
    }

    /// Selects `target`, if it matches the query, as when the picker opens on the choice in
    /// use.
    pub fn select(&mut self, target: Destination) {
        if let Some(at) = self.matched.iter().position(|(t, _)| *t == target) {
            self.selected = at;
        }
    }

    #[cfg(test)]
    pub fn query(&self) -> &str {
        &self.query
    }

    #[cfg(test)]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// The candidates that match the query, with the text shown for each: by group, and
    /// best first within each; ties keep the order of the entries.
    fn rematch(&mut self) {
        let query = fold(&self.query);
        let mut ranked: Vec<(u8, usize, &Entry)> = self
            .entries
            .iter()
            .filter_map(|e| Some((e.target.group(), rank_folded(&e.folded, &query)?, e)))
            .collect();
        ranked.sort_by_key(|(group, score, _)| (*group, *score));
        self.matched = ranked
            .into_iter()
            .map(|(.., e)| (e.target, e.shown.clone()))
            .collect();
    }

    /// The candidates that match the query, with the text shown for each: by group, and
    /// best first within each; ties keep the order of the targets.
    #[cfg(test)]
    pub fn matches(&self) -> Vec<(Destination, String)> {
        self.matched.clone()
    }

    /// The selected match, `None` when nothing matches.
    pub fn selected(&self) -> Option<Destination> {
        let at = self.selected.min(self.matched.len().saturating_sub(1));
        self.matched.get(at).map(|(target, _)| *target)
    }

    /// Names every target again, as `name` says, so that a project or a task renamed or
    /// deleted while the picker is open shows as it is now.
    pub fn rename(&mut self, name: impl Fn(Destination) -> String) {
        for entry in &mut self.entries {
            *entry = Entry::new(&self.purpose, entry.target, &name(entry.target));
        }
        self.rematch();
    }

    /// Enter submits the selected destination (and does nothing when none matches), Esc
    /// cancels, the arrows and the page keys go through the matches, and any other
    /// character without Ctrl or Alt is typed into the query, so `j`, `k` and `q` are
    /// text here. Typing goes back to the first match.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Destination> {
        let last = self.matched.len().saturating_sub(1);
        let selected = self.selected.min(last);
        self.selected = selected;
        match key.code {
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Enter => {
                return self
                    .matched
                    .get(selected)
                    .map_or(Outcome::Consumed, |&(target, _)| Outcome::Submit(target));
            }
            KeyCode::Down => self.selected = (selected + 1).min(last),
            KeyCode::Up => self.selected = selected.saturating_sub(1),
            KeyCode::PageDown => self.selected = (selected + PAGE_LINES).min(last),
            KeyCode::PageUp => self.selected = selected.saturating_sub(PAGE_LINES),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = last,
            KeyCode::Backspace => {
                self.query.pop();
                self.restart();
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.query.push(c);
                self.restart();
            }
            _ => return Outcome::Ignored,
        }
        Outcome::Consumed
    }

    /// Takes in the first row that the frame that drew it showed (see [`Picker::render`]).
    pub fn drawn(&mut self, scroll: usize) {
        self.scroll = scroll;
    }

    /// Draws the popup in the middle of `area` on its own surface with no frame: the title,
    /// the query with the terminal cursor after it, the matches under it, scrolled to keep
    /// the selection in view and the selected one across the popup's whole width, the note,
    /// and the keys at the bottom. Returns the first row it showed and the popup.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: Theme) -> (usize, Rect) {
        let matches = &self.matched;
        let selected = self.selected.min(matches.len().saturating_sub(1));
        let room = Panel::room(area);
        let note = self
            .note
            .as_deref()
            .map_or_else(Vec::new, |n| wrap(n, room));
        let (title, hint) = self.titles(room);
        let panel = Panel {
            heading: &title,
            subtitle: None,
            search: Some(&self.query),
            hint: &hint,
        };
        let PanelAreas {
            popup,
            body,
            cursor,
            ..
        } = panel.render(
            area,
            frame.buffer_mut(),
            theme,
            matches.len().max(1) + note.len(),
        );
        let pad = " ".repeat(usize::from(PAD));
        let items: Vec<ListItem> = if matches.is_empty() {
            vec![ListItem::new(Line::styled(
                format!("{pad}{}", fl!("tui-picker-no-match")),
                theme.dim(),
            ))]
        } else {
            matches
                .iter()
                .map(|(_, name)| ListItem::new(format!("{pad}{}", truncate(name.as_str(), room))))
                .collect()
        };
        let list = List::new(items).highlight_style(theme.popup_selection());
        let mut state = ListState::default()
            .with_offset(self.scroll)
            .with_selected((!matches.is_empty()).then_some(selected));
        let [rows, note_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(to_u16(note.len()))])
                .areas(body);
        frame.render_stateful_widget(list, rows, &mut state);
        if let Some(at) = state.selected() {
            let row = at.saturating_sub(state.offset());
            if row < usize::from(rows.height) {
                let y = rows.y + to_u16(row);
                super::put_selection_bar(frame.buffer_mut(), (rows.x, y), theme);
            }
        }
        let lines: Vec<Line> = (note.into_iter())
            .map(|row| Line::styled(row, theme.dim()))
            .collect();
        let note_area = Rect {
            x: note_area.x + PAD,
            width: to_u16(room),
            ..note_area
        };
        frame.render_widget(Paragraph::new(lines), note_area);
        if let Some(cursor) = cursor {
            frame.set_cursor_position(cursor);
        }
        (state.offset(), popup)
    }

    /// The popup's title and the keys for its foot; the title of a task to move is cut to
    /// fit `room` columns with the rest of the title.
    fn titles(&self, room: usize) -> (String, String) {
        match &self.purpose {
            Purpose::Move { title, .. } => (
                fl!(
                    "tui-picker-move-title",
                    title = truncate(title, room.saturating_sub(12))
                ),
                fl!("tui-picker-move-hint"),
            ),
            Purpose::MoveMany { ids } => (
                fl!("tui-picker-move-many-title", count = ids.len()),
                fl!("tui-picker-move-hint"),
            ),
            Purpose::StageTasks { name, .. } => (
                fl!(
                    "tui-picker-stage-title",
                    name = truncate(name, room.saturating_sub(24))
                ),
                fl!("tui-picker-stage-hint"),
            ),
            Purpose::Theme => (fl!("tui-picker-theme-title"), fl!("tui-picker-theme-hint")),
            Purpose::FactoryLayout => (
                fl!("tui-picker-factory-layout-title"),
                fl!("tui-picker-factory-layout-hint"),
            ),
            Purpose::DependOn { title, .. } => (
                fl!(
                    "tui-picker-depend-title",
                    title = truncate(title, room.saturating_sub(12))
                ),
                fl!("tui-picker-depend-hint"),
            ),
        }
    }

    /// The query changed: back to the first match, at the top.
    fn restart(&mut self) {
        self.rematch();
        self.selected = 0;
        self.scroll = 0;
    }
}

/// How well `query` matches `name`, ignoring case and accents: `None` unless the query
/// is a subsequence of the name, 0 when the match starts at the start of a word, and
/// otherwise one more than where it starts.
pub(super) fn rank(name: &str, query: &str) -> Option<usize> {
    rank_folded(&fold(name), &fold(query))
}

/// [`rank`] of a name and a query that are already folded.
fn rank_folded(name: &str, query: &str) -> Option<usize> {
    let name: Vec<char> = name.chars().collect();
    let query: Vec<char> = query.chars().collect();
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

/// How well `query` matches `name` word by word: the words of the query, split on spaces,
/// must each match as [`rank`] says, and the result is the worst of their ranks. `None`
/// when a word does not match, and `Some(0)` when the query has no words.
pub(in crate::tui) fn rank_words(name: &str, query: &str) -> Option<usize> {
    query
        .split(' ')
        .filter(|word| !word.is_empty())
        .try_fold(0, |worst, word| rank(name, word).map(|r| worst.max(r)))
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

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::layout::Position;
    use unicode_width::UnicodeWidthStr;

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press(picker: &mut Picker, code: KeyCode) -> Outcome<Destination> {
        picker.handle_key(key(code))
    }

    fn type_text(picker: &mut Picker, text: &str) {
        for c in text.chars() {
            assert_eq!(press(picker, KeyCode::Char(c)), Outcome::Consumed, "{c}");
        }
    }

    /// A picker over projects with these names, shown as they are, and their targets in the same
    /// order.
    fn picker(names: &[&str]) -> (Picker, Vec<Destination>) {
        let purpose = Purpose::StageTasks {
            project: ProjectId::now_v7(),
            stage: StageId::READY,
            name: "ready".into(),
        };
        picker_for(purpose, names)
    }

    fn picker_for(purpose: Purpose, names: &[&str]) -> (Picker, Vec<Destination>) {
        let targets: Vec<(Destination, String)> = names
            .iter()
            .map(|name| {
                (
                    Destination::Project(ProjectId::now_v7()),
                    (*name).to_string(),
                )
            })
            .collect();
        let ids = targets.iter().map(|(id, _)| *id).collect();
        (Picker::new(purpose, targets), ids)
    }

    fn names(picker: &Picker) -> Vec<String> {
        picker.matches().into_iter().map(|(_, name)| name).collect()
    }

    /// `count` projects named `project 00`, `project 01`…
    fn numbered(count: usize) -> (Picker, Vec<Destination>) {
        let names: Vec<String> = (0..count).map(|i| format!("project {i:02}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        picker(&names)
    }

    /// The picker drawn alone on a `width` × `height` screen: its text, row by row, and
    /// where the terminal cursor is. It keeps the scroll of that frame.
    fn draw(picker: &mut Picker, width: u16, height: u16) -> (String, Position) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut scroll = 0;
        terminal
            .draw(|frame| scroll = picker.render(frame, frame.area(), Theme::default()).0)
            .unwrap();
        picker.drawn(scroll);
        let cursor = terminal.get_cursor_position().unwrap();
        let buffer = terminal.backend().buffer();
        let screen = (0..buffer.area.height)
            .map(|y| {
                let mut line = String::new();
                let mut covered = 0;
                for x in 0..buffer.area.width {
                    if covered > 0 {
                        covered -= 1;
                        continue;
                    }
                    let symbol = buffer[(x, y)].symbol();
                    covered = symbol.width().saturating_sub(1);
                    line.push_str(symbol);
                }
                line.trim_end().to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        (screen, cursor)
    }

    #[test]
    fn the_note_is_drawn_under_the_list_and_is_no_row() {
        let (picker, targets) = numbered(2);
        let mut picker = picker.with_note("because".into());
        let (screen, _) = draw(&mut picker, 40, 14);
        let rows: Vec<&str> = screen.lines().collect();
        let last = rows.iter().position(|r| r.contains("project 01")).unwrap();
        assert!(rows[last + 1].contains("because"), "{screen}");
        // Neither selected nor filtered: Down stops at the last project, and a query that
        // matches only the note leaves no match.
        press(&mut picker, KeyCode::End);
        assert_eq!(picker.selected(), Some(targets[1]));
        type_text(&mut picker, "becau");
        assert_eq!(names(&picker), Vec::<String>::new());
        assert_eq!(picker.note(), Some("because"));
    }

    #[test]
    fn rank_is_zero_at_the_start_of_a_word() {
        assert_eq!(rank("nudo", "nu"), Some(0));
        for name in ["my nudo", "my-nudo", "my_nudo", "my/nudo", "my.nudo"] {
            assert_eq!(rank(name, "nu"), Some(0), "{name}");
        }
    }

    #[test]
    fn rank_is_one_past_the_start_inside_a_word() {
        assert_eq!(rank("bound", "nd"), Some(4));
        assert_eq!(rank("banana", "an"), Some(2));
        // Only the separators above start a word.
        assert_eq!(rank("my+nudo", "nu"), Some(4));
    }

    #[test]
    fn rank_is_none_unless_the_query_is_a_subsequence() {
        assert_eq!(rank("nudo", "dn"), None);
        assert_eq!(rank("nudo", "nudos"), None);
        assert_eq!(rank("", "a"), None);
    }

    #[test]
    fn an_empty_query_ranks_every_name_first() {
        assert_eq!(rank("nudo", ""), Some(0));
        assert_eq!(rank("", ""), Some(0));
    }

    #[test]
    fn rank_ignores_case_and_accents() {
        assert_eq!(rank("Café", "CAFE"), Some(0));
        assert_eq!(rank("cafe", "CAFÉ"), Some(0));
        assert_eq!(rank("Año nuevo", "ano"), Some(0));
        assert_eq!(rank("ÉCOLE", "ecole"), Some(0));
        assert_eq!(rank("Pingüino", "guino"), Some(4));
    }

    #[test]
    fn rank_prefers_a_later_word_start_to_an_earlier_match_inside_a_word() {
        // The `n` of `an` comes first, but the one after `-` starts a word.
        assert_eq!(rank("an-nudo", "nu"), Some(0));
        assert_eq!(rank("anudo", "nu"), Some(2));
    }

    #[test]
    fn word_starts_come_first_and_ties_keep_the_order_of_the_targets() {
        let (mut p, _) = picker(&["Inbox", "my-nudo", "bound", "nudo", "other"]);
        type_text(&mut p, "nd");
        assert_eq!(names(&p), ["my-nudo", "nudo", "bound"]);
    }

    #[test]
    fn an_empty_query_lists_every_target_in_order() {
        let (p, ids) = picker(&["Inbox", "nudo", "other"]);
        assert_eq!(p.query(), "");
        assert_eq!(names(&p), ["Inbox", "nudo", "other"]);
        assert_eq!(p.selected(), Some(ids[0]));
    }

    #[test]
    fn the_arrows_and_page_keys_stop_at_both_ends() {
        let (mut p, ids) = numbered(15);
        let at = |p: &mut Picker, code: KeyCode| {
            assert_eq!(press(p, code), Outcome::Consumed, "{code:?}");
            ids.iter().position(|id| Some(*id) == p.selected()).unwrap()
        };
        assert_eq!(at(&mut p, KeyCode::Up), 0);
        assert_eq!(at(&mut p, KeyCode::PageUp), 0);
        assert_eq!(at(&mut p, KeyCode::Down), 1);
        assert_eq!(at(&mut p, KeyCode::PageDown), 11);
        assert_eq!(at(&mut p, KeyCode::PageDown), 14);
        assert_eq!(at(&mut p, KeyCode::Down), 14);
        assert_eq!(at(&mut p, KeyCode::End), 14);
        assert_eq!(at(&mut p, KeyCode::PageUp), 4);
        assert_eq!(at(&mut p, KeyCode::Up), 3);
        assert_eq!(at(&mut p, KeyCode::PageUp), 0);
        assert_eq!(at(&mut p, KeyCode::End), 14);
        assert_eq!(at(&mut p, KeyCode::Home), 0);
    }

    #[test]
    fn typing_and_backspace_go_back_to_the_first_match_at_the_top() {
        let (mut p, ids) = numbered(30);
        press(&mut p, KeyCode::End);
        draw(&mut p, 60, 10);
        assert!(p.scroll > 0, "the last project is scrolled into view");

        type_text(&mut p, "1");
        assert_eq!(p.query(), "1");
        // `project 10` is the first whose `1` starts a word.
        assert_eq!(p.selected(), Some(ids[10]));
        assert_eq!(p.scroll, 0);

        press(&mut p, KeyCode::End);
        draw(&mut p, 60, 10);
        assert!(p.scroll > 0);
        assert_eq!(press(&mut p, KeyCode::Backspace), Outcome::Consumed);
        assert_eq!(p.query(), "");
        assert_eq!(p.selected(), Some(ids[0]));
        assert_eq!(p.scroll, 0);
    }

    #[test]
    fn backspace_on_an_empty_query_lists_every_target() {
        let (mut p, ids) = picker(&["Inbox", "nudo"]);
        press(&mut p, KeyCode::Down);
        assert_eq!(press(&mut p, KeyCode::Backspace), Outcome::Consumed);
        assert_eq!(p.query(), "");
        assert_eq!(names(&p), ["Inbox", "nudo"]);
        assert_eq!(p.selected(), Some(ids[0]));
    }

    #[test]
    fn enter_submits_the_selected_project() {
        let (mut p, ids) = picker(&["Inbox", "nudo", "other"]);
        press(&mut p, KeyCode::Down);
        assert_eq!(press(&mut p, KeyCode::Enter), Outcome::Submit(ids[1]));
    }

    #[test]
    fn enter_submits_the_match_of_the_typed_filter() {
        let (mut p, ids) = picker(&["Inbox", "nudo", "other"]);
        type_text(&mut p, "oth");
        assert_eq!(names(&p), ["other"]);
        assert_eq!(press(&mut p, KeyCode::Enter), Outcome::Submit(ids[2]));
    }

    #[test]
    fn esc_cancels() {
        let (mut p, _) = picker(&["Inbox", "nudo"]);
        assert_eq!(press(&mut p, KeyCode::Esc), Outcome::Cancel);
        type_text(&mut p, "nu");
        assert_eq!(press(&mut p, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn without_a_match_nothing_is_selected_and_enter_keeps_the_picker() {
        let (mut p, ids) = picker(&["Inbox", "nudo", "other"]);
        type_text(&mut p, "zzz");
        assert_eq!(p.matches(), []);
        assert_eq!(p.selected(), None);
        for code in [
            KeyCode::Down,
            KeyCode::Up,
            KeyCode::PageDown,
            KeyCode::PageUp,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::Enter,
        ] {
            assert_eq!(press(&mut p, code), Outcome::Consumed, "{code:?}");
        }
        assert_eq!(p.selected(), None);
        for _ in 0..3 {
            press(&mut p, KeyCode::Backspace);
        }
        assert_eq!(p.selected(), Some(ids[0]));
    }

    #[test]
    fn a_picker_without_targets_has_nothing_to_choose() {
        let (mut p, _) = picker(&[]);
        assert_eq!(p.matches(), []);
        for code in [KeyCode::Down, KeyCode::End, KeyCode::Up, KeyCode::Enter] {
            assert_eq!(press(&mut p, code), Outcome::Consumed, "{code:?}");
        }
        assert_eq!(p.selected(), None);
        let (screen, _) = draw(&mut p, 60, 10);
        assert!(screen.contains("No match"), "{screen}");
    }

    #[test]
    fn j_k_and_q_are_typed_into_the_query() {
        let (mut p, _) = picker(&["Inbox", "nudo"]);
        type_text(&mut p, "jkq");
        assert_eq!(p.query(), "jkq");
        assert_eq!(p.matches(), []);
    }

    #[test]
    fn ctrl_alt_tab_and_function_keys_are_ignored() {
        let (mut p, ids) = picker(&["Inbox", "nudo", "other"]);
        type_text(&mut p, "o");
        assert_eq!(names(&p), ["other", "Inbox", "nudo"]);
        press(&mut p, KeyCode::Down);
        let before = p.clone();
        for key in [
            KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT),
            key(KeyCode::Tab),
            key(KeyCode::F(1)),
        ] {
            assert_eq!(p.handle_key(key), Outcome::Ignored, "{key:?}");
        }
        assert_eq!(p, before);
        assert_eq!(p.query(), "o");
        assert_eq!(p.selected(), Some(ids[0]));
    }

    #[test]
    fn a_renamed_project_is_matched_and_listed_under_its_new_name() {
        let (mut p, ids) = picker(&["Inbox", "nudo", "other"]);
        let now = ["Inbox", "renamed", "other"];
        p.rename(|target| now[ids.iter().position(|i| *i == target).unwrap()].to_string());
        assert_eq!(names(&p), now);
        type_text(&mut p, "ren");
        assert_eq!(p.matches(), [(ids[1], "renamed".to_string())]);
        assert_eq!(press(&mut p, KeyCode::Enter), Outcome::Submit(ids[1]));
    }

    #[test]
    fn a_selection_past_the_matches_after_a_rename_is_kept_on_the_last() {
        let (mut p, ids) = picker(&["a1", "a2", "a3"]);
        type_text(&mut p, "a");
        press(&mut p, KeyCode::End);
        assert_eq!(p.selected(), Some(ids[2]));
        let now = ["a1", "a2", "b3"];
        p.rename(|target| now[ids.iter().position(|i| *i == target).unwrap()].to_string());
        assert_eq!(names(&p), ["a1", "a2"]);
        assert_eq!(p.selected(), Some(ids[1]));
        assert_eq!(press(&mut p, KeyCode::Up), Outcome::Consumed);
        assert_eq!(p.selected(), Some(ids[0]));
    }

    /// A move picker over a task (`child`, under `parent`), the top level, and a project.
    fn destinations() -> Picker {
        let purpose = Purpose::Move {
            id: TaskId::now_v7(),
            title: "moved".into(),
        };
        Picker::new(
            purpose,
            vec![
                (Destination::TopLevel, "No parent task".into()),
                (Destination::Parent(TaskId::now_v7()), "alpha".into()),
                (Destination::Parent(TaskId::now_v7()), "beta".into()),
                (Destination::Project(ProjectId::now_v7()), "alpha".into()),
            ],
        )
    }

    #[test]
    fn a_move_lists_the_groups_in_order_with_a_prefix_on_tasks_and_projects() {
        let p = destinations();
        assert_eq!(
            names(&p),
            [
                "No parent task",
                "Under: alpha",
                "Under: beta",
                "Project: alpha"
            ]
        );
    }

    #[test]
    fn typing_keeps_the_groups_apart_whatever_the_score() {
        let mut p = destinations();
        // `a` starts a word in `Under: alpha` and `Project: alpha` but not in `Under:
        // beta`, and `No parent task` is a match: groups come first, then the score.
        type_text(&mut p, "a");
        assert_eq!(
            names(&p),
            [
                "No parent task",
                "Under: alpha",
                "Under: beta",
                "Project: alpha"
            ]
        );
        type_text(&mut p, "l");
        assert_eq!(names(&p), ["Under: alpha", "Project: alpha"]);
        press(&mut p, KeyCode::Backspace);
        press(&mut p, KeyCode::Backspace);
        // The prefix is matched too.
        type_text(&mut p, "proj");
        assert_eq!(names(&p), ["Project: alpha"]);
    }

    #[test]
    fn a_picker_of_themes_previews_and_opens_on_the_one_in_use() {
        let targets = ["◐ nord", "◑ paper", "  mono"]
            .into_iter()
            .enumerate()
            .map(|(at, name)| (Destination::Theme(at), name.to_string()))
            .collect();
        let mut p = Picker::new(Purpose::Theme, targets);
        assert!(p.previews());
        assert_eq!(p.selected(), Some(Destination::Theme(0)));
        p.select(Destination::Theme(2));
        assert_eq!(p.selected(), Some(Destination::Theme(2)));
        // What is typed narrows the list, and the mark is part of what it matches.
        type_text(&mut p, "◑");
        assert_eq!(p.selected(), Some(Destination::Theme(1)));
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(Destination::Theme(1))
        );
        assert_eq!(press(&mut p, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn rename_names_each_kind_of_destination_again() {
        let mut p = destinations();
        p.rename(|destination| match destination {
            Destination::TopLevel => "No parent task".into(),
            Destination::Parent(_) => "gone".into(),
            Destination::Project(_) => "renamed".into(),
            Destination::Task(_) => "task".into(),
            Destination::Stage(_) => "stage".into(),
            Destination::Theme(_) => "theme".into(),
            Destination::FactoryLayout(_) => "layout".into(),
        });
        assert_eq!(
            names(&p),
            [
                "No parent task",
                "Under: gone",
                "Under: gone",
                "Project: renamed"
            ]
        );
    }

    #[test]
    fn the_stage_popup_lists_the_stages_then_none_in_the_order_given() {
        let purpose = Purpose::StageTasks {
            project: ProjectId::now_v7(),
            stage: StageId::READY,
            name: "ready".into(),
        };
        let mut p = Picker::new(
            purpose,
            vec![
                (Destination::Stage(Some(StageId::OPEN)), "open".into()),
                (
                    Destination::Stage(Some(StageId::NEEDS_INPUT)),
                    "needs".into(),
                ),
                (Destination::Stage(None), "No stage".into()),
            ],
        );
        assert_eq!(names(&p), ["open", "needs", "No stage"]);
        assert_eq!(p.selected(), Some(Destination::Stage(Some(StageId::OPEN))));
        type_text(&mut p, "no s");
        assert_eq!(p.selected(), Some(Destination::Stage(None)));
        let (screen, _) = draw(&mut p, 60, 16);
        assert!(screen.contains("Move the tasks of “ready” to"), "{screen}");
        assert!(screen.contains("enter move and delete"), "{screen}");
    }

    /// The picker drawn alone on a `width` × `height` screen, as the buffer and the popup.
    fn buffer_of(picker: &Picker, width: u16, height: u16) -> (ratatui::buffer::Buffer, Rect) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut popup = Rect::default();
        terminal
            .draw(|frame| popup = picker.render(frame, frame.area(), Theme::default()).1)
            .unwrap();
        (terminal.backend().buffer().clone(), popup)
    }

    #[test]
    fn the_popup_is_sixty_columns_wide_or_the_screen() {
        let (p, _) = picker(&["Inbox", "nudo"]);
        assert_eq!(buffer_of(&p, 100, 20).1.width, 60);
        assert_eq!(buffer_of(&p, 40, 20).1.width, 40);
    }

    #[test]
    fn the_selection_fills_the_popup_row_and_the_others_do_not() {
        let (p, _) = picker(&["Inbox", "nudo"]);
        let (buf, popup) = buffer_of(&p, 80, 20);
        let theme = Theme::default();
        let first = (popup.y..popup.bottom())
            .find(|&y| buf[(popup.x + super::PAD, y)].symbol() == "I")
            .expect("the first row");
        for x in popup.x..popup.right() {
            assert_eq!(buf[(x, first)].bg, theme.popup_selection_bg(), "x = {x}");
            assert_eq!(buf[(x, first + 1)].bg, theme.popup(), "x = {x}");
        }
        // The bar of the list's selection, in the popup's first column.
        assert_eq!(buf[(popup.x, first)].symbol(), "▌");
        assert_eq!(buf[(popup.x, first)].fg, theme.accent());
        assert_eq!(buf[(popup.x, first + 1)].symbol(), " ");
    }

    #[test]
    fn the_note_is_dimmed_and_inside_the_padding() {
        let (p, _) = numbered(1);
        let p = p.with_note("because".into());
        let (buf, popup) = buffer_of(&p, 80, 20);
        let (x, y) = (popup.x + super::PAD, popup.y + 6);
        assert_eq!(buf[(x, y)].symbol(), "b");
        assert_eq!(buf[(x, y)].fg, Theme::default().dim_color());
    }

    #[test]
    fn the_move_popup_cuts_a_long_task_title_to_fit() {
        let title = "a task title far too long for a narrow popup".to_string();
        let purpose = Purpose::Move {
            id: TaskId::now_v7(),
            title: title.clone(),
        };
        let (mut p, _) = picker_for(purpose, &["Inbox", "other"]);
        let (screen, _) = draw(&mut p, 30, 10);
        assert!(screen.contains("Move “a task title"), "{screen}");
        assert!(screen.contains("…”"), "{screen}");
        assert!(!screen.contains(&title), "{screen}");
        assert!(screen.contains("enter move   esc cancel"), "{screen}");
    }

    #[test]
    fn the_cursor_follows_the_typed_text_in_cells() {
        let (mut p, _) = picker(&["Inbox", "中文项目"]);
        let (_, before) = draw(&mut p, 60, 16);
        type_text(&mut p, "中文");
        let (screen, after) = draw(&mut p, 60, 16);
        assert!(screen.contains("中文"), "{screen}");
        assert_eq!(after.x, before.x + 4);
    }

    #[test]
    fn no_match_shows_a_row_that_says_so() {
        let (mut p, _) = picker(&["Inbox", "nudo"]);
        type_text(&mut p, "zzz");
        let (screen, _) = draw(&mut p, 60, 16);
        assert!(screen.contains("zzz"), "{screen}");
        assert!(screen.contains("No match"), "{screen}");
        assert!(!screen.contains("Inbox"), "{screen}");
    }

    #[test]
    fn a_short_screen_scrolls_to_keep_the_selection_in_view() {
        let (mut p, _) = numbered(20);
        press(&mut p, KeyCode::End);
        let (screen, _) = draw(&mut p, 80, 12);
        assert!(screen.contains("project 19"), "{screen}");
        assert!(!screen.contains("project 00"), "{screen}");
        // The scroll is kept: going up one row does not move the list.
        press(&mut p, KeyCode::Up);
        let (again, _) = draw(&mut p, 80, 12);
        assert!(again.contains("project 18"), "{again}");
        assert!(again.contains("project 19"), "{again}");
        assert!(!again.contains("project 00"), "{again}");
    }

    #[test]
    fn it_draws_at_any_size() {
        let (mut p, _) = numbered(5);
        type_text(&mut p, "pro");
        for width in 1..=60 {
            for height in 1..=8 {
                draw(&mut p, width, height);
            }
        }
    }

    #[test]
    fn matches_are_the_same_before_and_after_a_frame() {
        let (mut p, _) = numbered(30);
        type_text(&mut p, "pr 1");
        let before = p.matches();
        draw(&mut p, 40, 12);
        assert_eq!(p.matches(), before);
    }

    #[test]
    fn a_rename_updates_the_matches() {
        let (mut p, ids) = picker(&["alpha", "beta"]);
        type_text(&mut p, "gam");
        assert_eq!(p.matches().len(), 0);
        p.rename(|t| if t == ids[1] { "gamma" } else { "alpha" }.to_string());
        assert_eq!(p.matches(), [(ids[1], "gamma".to_string())]);
    }

    #[test]
    fn typing_ranks_the_targets_again() {
        let (mut p, ids) = picker(&["bound", "nudo"]);
        type_text(&mut p, "nd");
        assert_eq!(p.matches().len(), 2);
        assert_eq!(p.matches()[0].0, ids[1]);
        press(&mut p, KeyCode::Backspace);
        type_text(&mut p, "x");
        assert_eq!(p.matches().len(), 0);
    }
}

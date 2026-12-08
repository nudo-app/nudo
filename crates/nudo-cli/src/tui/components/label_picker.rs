//! The popup that chooses a task's labels: the labels of its project, each checked when the
//! task has it, narrowed down by what is typed, and a row that creates a label of the name
//! typed when no label has it. It knows nothing of `App`: it is handed the labels and the
//! task's names when it opens, and says which labels to put on and take off.
//!
//! The same popup chooses the labels the list is filtered by ([`LabelPurpose::Filter`]):
//! there it lists the labels of the tasks the view can show, has no row that creates one,
//! and `enter` gives the labels checked.

use nudo_core::model::{MAX_LABEL_CHARS, Rgb, TaskId};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::Outcome;
use super::picker::rank_words;
use crate::tui::shared::keymap::PAGE_LINES;
use crate::tui::shared::pill;
use crate::tui::shared::text::{split_hints, to_u16, truncate};
use crate::tui::shared::theme::Theme;

/// What the picker asks for: the labels to put on the task and to take off it, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabelChange {
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

impl LabelChange {
    /// Whether it changes nothing.
    pub fn is_empty(&self) -> bool {
        self.add.is_empty() && self.remove.is_empty()
    }
}

/// A label the picker lists.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice {
    name: String,
    /// `None` for a label created here, whose color the server picks once it is saved.
    color: Option<Rgb>,
    /// Whether the task had it when the picker opened.
    had: bool,
    checked: bool,
}

/// What the picker chooses labels for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelPurpose {
    /// The labels of a task, which `enter` saves.
    Task(TaskId),
    /// The labels the list is filtered by, which only change what the screen shows.
    Filter,
    /// The labels of a task being added, which `enter` hands back to the new-task input:
    /// nothing is written, and a label created here exists once the task is saved.
    Draft,
}

/// A row of the popup: a label, or the one that creates a label of the name typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Label(usize),
    Create,
}

/// The popup that chooses the labels of a task, titled with its `title`, or those the
/// list is filtered by.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelPicker {
    purpose: LabelPurpose,
    title: String,
    choices: Vec<Choice>,
    query: String,
    /// Position of the selection among the rows; every use clamps it.
    selected: usize,
    /// Whether the user moved the selection since the last time the query changed: only
    /// then is the selected row a choice, and `space` toggles it with text typed.
    navigated: bool,
    /// Whether `space` or `tab` toggled a row since the query last changed, so that
    /// `enter` only saves instead of undoing it.
    toggled: bool,
    /// First visible row, kept between frames as the project picker keeps it.
    scroll: usize,
}

impl LabelPicker {
    /// A picker over `labels` (names and colors, in the order to list them), with those the
    /// task has (`has`, matched ignoring ASCII case, as the server does) checked, nothing
    /// typed and nothing selected until an arrow selects a row.
    pub fn new(task: TaskId, title: String, labels: Vec<(String, Rgb)>, has: &[String]) -> Self {
        Self::with_purpose(LabelPurpose::Task(task), title, labels, has)
    }

    /// A picker of the labels to filter the list by, over `labels`, with those of the
    /// `active` filter checked.
    pub fn filter(labels: Vec<(String, Rgb)>, active: &[String]) -> Self {
        Self::with_purpose(LabelPurpose::Filter, String::new(), labels, active)
    }

    /// A picker of the labels of a task being added, titled with the prompt's `title`, over
    /// `labels`, with those `chosen` checked. A chosen name that is not among them was
    /// created in an earlier visit: it is listed too, without a color.
    pub fn draft(title: String, labels: Vec<(String, Rgb)>, chosen: &[String]) -> Self {
        let mut picker = Self::with_purpose(LabelPurpose::Draft, title, labels, chosen);
        for name in chosen {
            if !picker.choices.iter().any(|c| c.name == *name) {
                picker.choices.push(Choice {
                    name: name.clone(),
                    color: None,
                    had: false,
                    checked: true,
                });
            }
        }
        picker
    }

    fn with_purpose(
        purpose: LabelPurpose,
        title: String,
        labels: Vec<(String, Rgb)>,
        has: &[String],
    ) -> Self {
        let choices = labels
            .into_iter()
            .map(|(name, color)| {
                let had = has.iter().any(|h| h.eq_ignore_ascii_case(&name));
                Choice {
                    name,
                    color: Some(color),
                    had,
                    checked: had,
                }
            })
            .collect();
        Self {
            purpose,
            title,
            choices,
            query: String::new(),
            selected: 0,
            navigated: false,
            toggled: false,
            scroll: 0,
        }
    }

    /// What it chooses labels for.
    pub fn purpose(&self) -> LabelPurpose {
        self.purpose
    }

    /// The names of the labels checked, in the order they are listed.
    pub fn checked(&self) -> Vec<String> {
        self.choices
            .iter()
            .filter(|c| c.checked)
            .map(|c| c.name.clone())
            .collect()
    }

    /// Whether the key would write: `enter` saves a task's labels, while a filter only
    /// changes what the screen shows.
    pub fn may_write(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter && matches!(self.purpose, LabelPurpose::Task(_))
    }

    #[cfg(test)]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The names of the rows, as shown: the labels checked with `[x]`, and the row that
    /// creates one as `+ name`.
    #[cfg(test)]
    pub fn shown(&self) -> Vec<String> {
        self.rows()
            .into_iter()
            .map(|row| match row {
                Row::Label(i) => {
                    let choice = &self.choices[i];
                    format!(
                        "[{}] {}",
                        if choice.checked { 'x' } else { ' ' },
                        choice.name
                    )
                }
                Row::Create => format!("+ {}", self.query.trim()),
            })
            .collect()
    }

    /// The labels to put on and to take off, from what is checked now and what the task
    /// had.
    pub fn change(&self) -> LabelChange {
        let names = |keep: fn(&Choice) -> bool| {
            self.choices
                .iter()
                .filter(|c| keep(c))
                .map(|c| c.name.clone())
                .collect()
        };
        LabelChange {
            add: names(|c| c.checked && !c.had),
            remove: names(|c| c.had && !c.checked),
        }
    }

    /// The name typed, trimmed, when no label has it yet (ignoring ASCII case), so that it
    /// can be created; never for a filter, which only lists labels that exist.
    fn new_name(&self) -> Option<&str> {
        if self.purpose == LabelPurpose::Filter {
            return None;
        }
        let name = self.query.trim();
        let taken = self
            .choices
            .iter()
            .any(|c| c.name.eq_ignore_ascii_case(name));
        (!name.is_empty() && !taken).then_some(name)
    }

    /// The rows: the labels that match what is typed, best first and otherwise in their
    /// order, then the one that creates a label, if the name is new.
    fn rows(&self) -> Vec<Row> {
        let query = self.query.trim();
        // A label of exactly the name typed (ignoring ASCII case) comes first, so that
        // `enter` acts on it.
        let mut ranked: Vec<((bool, usize), usize)> = self
            .choices
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let score = rank_words(&c.name, query)?;
                Some(((!c.name.eq_ignore_ascii_case(query), score), i))
            })
            .collect();
        ranked.sort_by_key(|(key, _)| *key);
        let mut rows: Vec<Row> = ranked.into_iter().map(|(_, i)| Row::Label(i)).collect();
        if self.new_name().is_some() {
            rows.push(Row::Create);
        }
        rows
    }

    /// Whether `space` toggles the selected row rather than being typed: only once the user
    /// navigated to a label with the arrows. It never creates a label.
    fn space_toggles(&self, selected: Option<Row>) -> bool {
        self.navigated && matches!(selected, Some(Row::Label(_)))
    }

    /// Once the arrows navigated to a row, `tab` and `space` check or uncheck the selected
    /// label, and `tab` creates the one typed on its row; before that, `tab` does nothing.
    /// `enter` saves the labels checked: with something typed, it first does what `tab`
    /// does, so that typing a name and `enter` puts that label on (or takes it off),
    /// unless `tab` or `space` already toggled a row since the query last changed, in
    /// which case it only saves (the row that creates a label is still created). `esc`
    /// cancels. Any other character without Ctrl or Alt is typed, spaces included, as a
    /// name can have them; typing or deleting forgets the navigation. The arrows and the
    /// page keys go through the rows.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<LabelChange> {
        let rows = self.rows();
        let last = rows.len().saturating_sub(1);
        self.selected = self.selected.min(last);
        let selected = rows.get(self.selected).copied();
        match key.code {
            KeyCode::Esc => Outcome::Cancel,
            KeyCode::Enter => {
                if let Some(row) = selected.filter(|row| {
                    !self.query.trim().is_empty() && (!self.toggled || *row == Row::Create)
                }) {
                    self.toggle(row);
                }
                Outcome::Submit(self.change())
            }
            // Without a row chosen with the arrows, `tab` has nothing to check.
            KeyCode::Tab if self.navigated => self.toggle_selected(selected),
            KeyCode::Tab => Outcome::Consumed,
            KeyCode::Char(' ') if self.space_toggles(selected) => self.toggle_selected(selected),
            KeyCode::Backspace => {
                self.query.pop();
                self.restart();
                Outcome::Consumed
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if self.query.chars().count() < MAX_LABEL_CHARS {
                    self.query.push(c);
                }
                self.restart();
                Outcome::Consumed
            }
            code => self.navigate(code, last),
        }
    }

    /// The arrows, the page keys, `home` and `end` move the selection over rows up to
    /// `last`.
    fn navigate(&mut self, code: KeyCode, last: usize) -> Outcome<LabelChange> {
        // Nothing is selected until an arrow selects the first row.
        let at = self.selected;
        if !self.navigated && code != KeyCode::End {
            if !matches!(
                code,
                KeyCode::Down | KeyCode::Up | KeyCode::PageDown | KeyCode::PageUp | KeyCode::Home
            ) {
                return Outcome::Ignored;
            }
            self.selected = 0;
            self.navigated = true;
            return Outcome::Consumed;
        }
        self.selected = match code {
            KeyCode::Down => (at + 1).min(last),
            KeyCode::Up => at.saturating_sub(1),
            KeyCode::PageDown => (at + PAGE_LINES).min(last),
            KeyCode::PageUp => at.saturating_sub(PAGE_LINES),
            KeyCode::Home => 0,
            KeyCode::End => last,
            _ => return Outcome::Ignored,
        };
        self.navigated = true;
        Outcome::Consumed
    }

    /// A click on the row at `index` (counted among all the rows, not only those in view)
    /// selects it and checks or unchecks a label, as `space` does, or creates the label
    /// typed on the row that creates one, checked, as `tab` does.
    pub fn click(&mut self, index: usize) {
        if let Some(row) = self.rows().get(index).copied() {
            self.selected = index;
            self.navigated = true;
            self.toggle(row);
            self.toggled = true;
        }
    }

    /// Toggles the `selected` row, if there is one, and stays open.
    fn toggle_selected(&mut self, selected: Option<Row>) -> Outcome<LabelChange> {
        if let Some(row) = selected {
            self.toggle(row);
            self.toggled = true;
        }
        Outcome::Consumed
    }

    /// Checks or unchecks a label; the row that creates one adds it checked, and the list
    /// shows every label again, with the new one selected.
    fn toggle(&mut self, row: Row) {
        match row {
            Row::Label(i) => self.choices[i].checked = !self.choices[i].checked,
            Row::Create => {
                let name = self.query.trim().to_string();
                self.choices.push(Choice {
                    name,
                    color: None,
                    had: false,
                    checked: true,
                });
                self.query.clear();
                self.selected = self.choices.len() - 1;
                self.navigated = true;
            }
        }
    }

    /// Takes in the first row that the frame that drew it showed (see [`Self::render`]).
    pub fn drawn(&mut self, scroll: usize) {
        self.scroll = scroll;
    }

    /// Draws the popup in the middle of `area`, on a surface of its own with no frame: its
    /// title, wrapped, with `esc` at the right; what is typed, with the terminal cursor after
    /// it, or a faint word that says what it is for; the rows, each label a check and a pill
    /// (with round caps when `rounded`), scrolled to keep the selection in view; and the
    /// keys at the bottom. Returns the first row it showed, the popup and where its rows
    /// are.
    pub fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: Theme,
        rounded: bool,
    ) -> (usize, Rect, Rect) {
        /// Columns between the popup's edges and its text.
        const PAD: u16 = 2;
        let rows = self.rows();
        let selected = self.selected.min(rows.len().saturating_sub(1));
        let width = LABEL_POPUP_WIDTH.min(area.width);
        let room = usize::from(width.saturating_sub(2 * PAD));
        let toggles = self.space_toggles(rows.get(selected).copied());
        let (heading, subtitle, hint) = self.texts(toggles);
        let esc = "esc";
        let heading = truncate(&heading, room.saturating_sub(esc.len() + 2));
        let subtitle = subtitle.map_or_else(Vec::new, |s| wrap_words(&s, room, 2));
        // Above the rows: a padding row, the heading, the subtitle, a blank row, the input
        // and a blank row; below them, a blank row, the keys and a padding row.
        let above = 1 + 1 + subtitle.len() + 3;
        let below = 3;
        let wanted = above + rows.len().max(1) + below;
        let height = to_u16(wanted).min(area.height);
        let popup = Rect {
            x: area.x + (area.width - width) / 2,
            y: area.y + (area.height - height) / 2,
            width,
            height,
        };
        let surface = theme.popup();
        let base = Style::new().bg(surface);
        frame.render_widget(Clear, popup);
        frame.buffer_mut().set_style(popup, base);
        let line_at = |row: usize| Rect {
            x: popup.x + PAD,
            y: popup.y + to_u16(row),
            width: to_u16(room),
            height: 1,
        };
        let fits = |row: usize| row < usize::from(popup.height);
        let buf = frame.buffer_mut();
        let mut row = 1;
        if fits(row) {
            let at = line_at(row);
            Paragraph::new(Line::styled(
                heading,
                theme.text().add_modifier(Modifier::BOLD),
            ))
            .render(at, buf);
            let esc_at = Rect {
                x: at.right().saturating_sub(to_u16(esc.len())),
                width: to_u16(esc.len()),
                ..at
            };
            Paragraph::new(Line::styled(esc, theme.dim())).render(esc_at, buf);
        }
        row += 1;
        for line in subtitle {
            if fits(row) {
                Paragraph::new(Line::styled(line, theme.dim())).render(line_at(row), buf);
            }
            row += 1;
        }
        row += 1;
        let input = line_at(row);
        let input_fits = fits(row);
        if input_fits {
            let typed = if self.query.is_empty() {
                Line::styled(fl!("tui-hint-search"), theme.dim())
            } else {
                Line::styled(self.query.clone(), theme.text())
            };
            Paragraph::new(typed).render(input, buf);
        }
        row += 2;
        let visible = usize::from(popup.height).saturating_sub(row + below);
        let list = Rect {
            x: popup.x,
            y: popup.y + to_u16(row),
            width: popup.width,
            height: to_u16(visible),
        };
        let offset = self.offset(selected, rows.len(), visible);
        self.draw_rows(
            buf,
            (&rows, selected, offset),
            list,
            (PAD, room),
            (theme, rounded),
        );
        let keys_row = usize::from(popup.height).saturating_sub(2);
        if keys_row > row {
            Paragraph::new(key_hints(&hint, theme)).render(line_at(keys_row), buf);
        }
        // On a screen too short for the input's row, there is nowhere to put the cursor.
        if input_fits {
            let typed = self.query.width();
            let cursor = input.x.saturating_add(to_u16(typed));
            frame.set_cursor_position((cursor.min(input.right().saturating_sub(1)), input.y));
        }
        (offset, popup, list)
    }

    /// Draws the `rows` from `offset` in `list`, the `selected` one across the popup's whole
    /// width, their text `pad` columns in and `room` wide; a faint line when there is none.
    fn draw_rows(
        &self,
        buf: &mut ratatui::buffer::Buffer,
        (rows, selected, offset): (&[Row], usize, usize),
        list: Rect,
        (pad, room): (u16, usize),
        (theme, rounded): (Theme, bool),
    ) {
        let text_at = |y: u16| Rect {
            x: list.x + pad,
            y,
            width: to_u16(room),
            height: 1,
        };
        if rows.is_empty() && list.height > 0 {
            let empty = match self.purpose {
                _ if !self.query.is_empty() => fl!("tui-picker-no-match"),
                LabelPurpose::Task(_) | LabelPurpose::Draft => fl!("tui-labels-none"),
                LabelPurpose::Filter => fl!("tui-label-filter-none"),
            };
            Paragraph::new(Line::styled(truncate(&empty, room), theme.dim()))
                .render(text_at(list.y), buf);
        }
        let visible = usize::from(list.height);
        for (i, item) in rows.iter().enumerate().skip(offset).take(visible) {
            let y = list.y + to_u16(i - offset);
            if self.navigated && i == selected {
                let bar = Rect {
                    y,
                    height: 1,
                    ..list
                };
                buf.set_style(bar, Style::new().bg(theme.selection_bg()));
            }
            let line = self.row_line(*item, room, theme, rounded);
            Paragraph::new(line).render(text_at(y), buf);
        }
    }

    /// The first row in view, of `total`, when `visible` fit: the selection stays in view,
    /// and without one the list stays where it was.
    fn offset(&self, selected: usize, total: usize, visible: usize) -> usize {
        let offset = self.scroll.min(total.saturating_sub(visible));
        match () {
            () if !self.navigated => offset,
            () if selected < offset => selected,
            () if visible > 0 && selected >= offset + visible => selected + 1 - visible,
            () => offset,
        }
    }

    /// The heading, the line under it (the task the labels are for) and the keys, for
    /// whether `space` toggles.
    fn texts(&self, toggles: bool) -> (String, Option<String>, String) {
        match self.purpose {
            LabelPurpose::Task(_) | LabelPurpose::Draft => (
                fl!("tui-labels-heading"),
                Some(self.title.clone()),
                match (self.purpose, toggles) {
                    (LabelPurpose::Draft, true) => fl!("tui-labels-draft-hint"),
                    (LabelPurpose::Draft, false) => fl!("tui-labels-draft-hint-typed"),
                    (_, true) => fl!("tui-labels-hint"),
                    (_, false) => fl!("tui-labels-hint-typed"),
                },
            ),
            LabelPurpose::Filter => (
                fl!("tui-label-filter-title"),
                None,
                if toggles {
                    fl!("tui-label-filter-hint")
                } else {
                    fl!("tui-label-filter-hint-typed")
                },
            ),
        }
    }

    /// A row as drawn in `room` columns: a label's check and pill, or what creating one
    /// says.
    fn row_line(&self, row: Row, room: usize, theme: Theme, rounded: bool) -> Line<'static> {
        match row {
            Row::Label(i) => {
                let choice = &self.choices[i];
                let check = if choice.checked { "✓ " } else { "  " };
                let (bg, fg) = choice
                    .color
                    .map_or_else(|| theme.plain_label_pill(), |c| theme.label_pill(c));
                let name = truncate(&choice.name, room.saturating_sub(6));
                let mut spans = vec![Span::styled(check, Style::new().fg(theme.success()))];
                spans.extend(pill::pill(&name, bg, fg, rounded));
                Line::from(spans)
            }
            Row::Create => {
                let create = fl!("tui-labels-create", name = self.query.trim());
                Line::styled(
                    format!("+ {}", truncate(&create, room.saturating_sub(2))),
                    Style::new().fg(theme.accent()),
                )
            }
        }
    }

    /// What is typed changed: back to the first row, at the top, with the navigation
    /// forgotten.
    fn restart(&mut self) {
        self.selected = 0;
        self.navigated = false;
        self.toggled = false;
        self.scroll = 0;
    }
}

/// Width of the popup, as far as the screen allows.
const LABEL_POPUP_WIDTH: u16 = 60;

/// `text` in lines of up to `width` columns, broken between words, at most `max` of them;
/// the last one ends in `…` when the text goes on.
fn wrap_words(text: &str, width: usize, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let wanted = if line.is_empty() {
            word.width()
        } else {
            line.width() + 1 + word.width()
        };
        if wanted > width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > max {
        let rest = lines.split_off(max - 1).join(" ");
        lines.push(truncate(&format!("{rest} …"), width));
        lines.truncate(max);
    }
    lines.into_iter().map(|l| truncate(&l, width)).collect()
}

/// The keys of a popup's foot, such as «space check · enter save»: each key in the text's
/// color and what it does faint, a wide gap between them.
fn key_hints(hint: &str, theme: Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, what)) in split_hints(hint).enumerate() {
        if i > 0 {
            spans.push(Span::raw("   "));
        }
        spans.push(Span::styled(
            key.to_string(),
            theme.text().add_modifier(Modifier::BOLD),
        ));
        if !what.is_empty() {
            spans.push(Span::styled(format!(" {what}"), theme.dim()));
        }
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press(picker: &mut LabelPicker, code: KeyCode) -> Outcome<LabelChange> {
        picker.handle_key(key(code))
    }

    fn type_text(picker: &mut LabelPicker, text: &str) {
        for c in text.chars() {
            assert_eq!(press(picker, KeyCode::Char(c)), Outcome::Consumed, "{c}");
        }
    }

    /// A picker over labels of these names, for a task that has those in `has`.
    fn picker(names: &[&str], has: &[&str]) -> LabelPicker {
        let labels = names
            .iter()
            .map(|n| ((*n).to_string(), Rgb::new(0xd9, 0x3f, 0x0b)))
            .collect();
        let has: Vec<String> = has.iter().map(|h| (*h).to_string()).collect();
        LabelPicker::new(TaskId::now_v7(), "write docs".into(), labels, &has)
    }

    fn change(add: &[&str], remove: &[&str]) -> LabelChange {
        let names = |n: &[&str]| n.iter().map(|s| (*s).to_string()).collect();
        LabelChange {
            add: names(add),
            remove: names(remove),
        }
    }

    /// A hint of the catalog as the popup's foot draws it, a wide gap for each `·`.
    fn shown_hint(id: &str) -> String {
        crate::i18n::LOADER.get(id).replace(" · ", "   ")
    }

    /// The picker drawn alone on a `width` × `height` screen, as text rows; it keeps the
    /// scroll of that frame.
    fn draw(picker: &mut LabelPicker, width: u16, height: u16, rounded: bool) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut scroll = 0;
        terminal
            .draw(|frame| {
                scroll = picker
                    .render(frame, frame.area(), Theme::default(), rounded)
                    .0;
            })
            .unwrap();
        picker.drawn(scroll);
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| {
                let line: String = (0..width).map(|x| buffer[(x, y)].symbol()).collect();
                line.trim_end().to_string()
            })
            .collect()
    }

    #[test]
    fn it_opens_with_the_task_s_labels_checked_ignoring_case() {
        let p = picker(&["bug", "type/ui", "wip"], &["BUG", "wip"]);
        assert_eq!(p.shown(), ["[x] bug", "[ ] type/ui", "[x] wip"]);
        assert!(p.change().is_empty());
    }

    #[test]
    fn with_text_space_toggles_after_navigating_and_types_before() {
        let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
        type_text(&mut p, "type");
        // Not navigated: space types.
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.query(), "type ");
        press(&mut p, KeyCode::Backspace);
        // The first arrow selects the first row.
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.query(), "type");
        assert_eq!(p.shown(), ["[x] type/ui", "[ ] type/api", "+ type"]);
        // The selection stays: a second space unchecks it.
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.shown(), ["[ ] type/ui", "[ ] type/api", "+ type"]);
        // Typing forgets the navigation.
        type_text(&mut p, "/");
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.query(), "type/ ");
    }

    #[test]
    fn enter_only_saves_after_a_space_or_tab_toggle_under_the_same_query() {
        for toggle in [KeyCode::Char(' '), KeyCode::Tab] {
            let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
            type_text(&mut p, "type");
            press(&mut p, KeyCode::Down);
            press(&mut p, KeyCode::Down);
            press(&mut p, toggle);
            assert_eq!(
                press(&mut p, KeyCode::Enter),
                Outcome::Submit(change(&["type/api"], &[]))
            );
        }
        // Moving away from the toggled row, even back to it, does not make `enter` undo it.
        let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
        type_text(&mut p, "type");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        press(&mut p, KeyCode::Up);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/api"], &[]))
        );
        let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
        type_text(&mut p, "type");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        press(&mut p, KeyCode::Up);
        press(&mut p, KeyCode::Down);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/api"], &[]))
        );
        // Typing again forgets the toggle: a name and `enter` checks that label.
        let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
        type_text(&mut p, "type");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        press(&mut p, KeyCode::Backspace);
        type_text(&mut p, "e");
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/ui", "type/api"], &[]))
        );
    }

    #[test]
    fn a_key_that_does_not_move_the_selection_keeps_enter_from_undoing_a_toggle() {
        let mut p = picker(&["bug"], &[]);
        type_text(&mut p, "bug");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        press(&mut p, KeyCode::Up);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["bug"], &[]))
        );
    }

    #[test]
    fn enter_on_the_create_row_still_creates_after_a_toggle() {
        let mut p = picker(&["bug", "type/ui"], &[]);
        type_text(&mut p, "type");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Tab);
        press(&mut p, KeyCode::Down);
        assert_eq!(p.shown(), ["[x] type/ui", "+ type"]);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/ui", "type"], &[]))
        );
    }

    #[test]
    fn in_the_filter_enter_only_saves_after_a_toggle() {
        let labels = vec![
            ("type/ui".to_string(), Rgb::new(1, 2, 3)),
            ("type/api".to_string(), Rgb::new(1, 2, 3)),
        ];
        let mut f = LabelPicker::filter(labels, &[]);
        type_text(&mut f, "type");
        press(&mut f, KeyCode::Down);
        press(&mut f, KeyCode::Down);
        press(&mut f, KeyCode::Char(' '));
        press(&mut f, KeyCode::Enter);
        assert_eq!(f.checked(), ["type/api"]);
    }

    #[test]
    fn backspace_after_navigating_forgets_the_navigation() {
        let mut p = picker(&["bug", "type/ui", "type/api"], &[]);
        type_text(&mut p, "type");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Backspace);
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.query(), "typ ");
        assert!(p.change().is_empty());
    }

    #[test]
    fn a_navigated_space_on_the_create_row_types_and_does_not_create() {
        let mut p = picker(&["bug"], &[]);
        type_text(&mut p, "zzz");
        press(&mut p, KeyCode::Down);
        assert_eq!(p.shown(), ["+ zzz"]);
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.query(), "zzz ");
        assert!(p.change().is_empty());
    }

    #[test]
    fn the_hint_tells_what_space_does_in_each_state() {
        let hint = |p: &mut LabelPicker| draw(p, 60, 16, false).join("\n");
        let mut p = picker(&["bug", "type/ui"], &[]);
        // Nothing is chosen yet: the arrows come first, even with nothing typed.
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-hint-typed")));
        type_text(&mut p, "type/ui");
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-hint-typed")));
        press(&mut p, KeyCode::Down);
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-hint")));
        let mut f = LabelPicker::filter(vec![("bug".into(), Rgb::new(1, 2, 3))], &[]);
        type_text(&mut f, "b");
        assert!(hint(&mut f).contains(&shown_hint("tui-label-filter-hint-typed")));
        press(&mut f, KeyCode::Down);
        assert!(hint(&mut f).contains(&shown_hint("tui-label-filter-hint")));
    }

    #[test]
    fn the_search_goes_word_by_word() {
        let mut p = picker(&["type/ui", "priority/high", "bug"], &[]);
        type_text(&mut p, "type ui");
        assert_eq!(p.shown(), ["[ ] type/ui", "+ type ui"]);
        let mut p = picker(&["type/ui", "priority/high", "bug"], &[]);
        type_text(&mut p, "prio h");
        assert_eq!(p.shown()[0], "[ ] priority/high");
    }

    #[test]
    fn space_and_tab_toggle_the_selected_label_and_enter_saves() {
        let mut p = picker(&["bug", "type/ui", "wip"], &["bug"]);
        press(&mut p, KeyCode::Down);
        assert_eq!(press(&mut p, KeyCode::Char(' ')), Outcome::Consumed);
        press(&mut p, KeyCode::Down);
        assert_eq!(press(&mut p, KeyCode::Tab), Outcome::Consumed);
        assert_eq!(p.shown(), ["[ ] bug", "[x] type/ui", "[ ] wip"]);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/ui"], &["bug"]))
        );
    }

    #[test]
    fn toggling_twice_changes_nothing() {
        let mut p = picker(&["bug"], &[]);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&[], &[]))
        );
    }

    #[test]
    fn typing_narrows_the_labels_down_and_enter_toggles_the_best_match() {
        let mut p = picker(&["bug", "priority: high", "type/ui"], &[]);
        type_text(&mut p, "prio h");
        assert_eq!(p.query(), "prio h", "a space is typed once something is");
        assert_eq!(p.shown(), ["[ ] priority: high", "+ prio h"]);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["priority: high"], &[]))
        );
    }

    #[test]
    fn the_label_named_exactly_as_typed_comes_first_and_enter_toggles_it() {
        let mut p = picker(&["a-bug", "bug", "bugfix"], &[]);
        type_text(&mut p, "BUG");
        assert_eq!(p.shown(), ["[ ] bug", "[ ] a-bug", "[ ] bugfix"]);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["bug"], &[]))
        );
    }

    #[test]
    fn enter_on_a_label_the_task_has_takes_it_off() {
        let mut p = picker(&["bug", "type/ui"], &["type/ui"]);
        type_text(&mut p, "ui");
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&[], &["type/ui"]))
        );
    }

    #[test]
    fn a_new_name_can_be_created_with_enter() {
        let mut p = picker(&["bug"], &[]);
        type_text(&mut p, "Needs review ");
        assert_eq!(p.shown(), ["+ Needs review"]);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["Needs review"], &[]))
        );
    }

    #[test]
    fn tab_on_the_create_row_creates_a_label_checked_and_shows_every_label_again() {
        let mut p = picker(&["bug"], &["bug"]);
        type_text(&mut p, "wip");
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Tab);
        assert_eq!(p.query(), "");
        assert_eq!(p.shown(), ["[x] bug", "[x] wip"]);
        // The new one is selected: space takes it back.
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.shown(), ["[x] bug", "[ ] wip"]);
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["wip"], &[]))
        );
    }

    #[test]
    fn a_name_a_label_has_in_another_case_is_not_offered_again() {
        let mut p = picker(&["Bug"], &[]);
        type_text(&mut p, "bug");
        assert_eq!(p.shown(), ["[ ] Bug"]);
    }

    #[test]
    fn esc_cancels_and_ctrl_keys_are_not_typed() {
        let mut p = picker(&["bug"], &[]);
        press(&mut p, KeyCode::Char(' '));
        let ctrl = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL);
        assert_eq!(p.handle_key(ctrl), Outcome::Ignored);
        assert_eq!(press(&mut p, KeyCode::F(2)), Outcome::Ignored);
        assert_eq!(press(&mut p, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn backspace_and_the_arrows_move_around() {
        let mut p = picker(&["a1", "a2", "b1"], &[]);
        type_text(&mut p, "bx");
        assert_eq!(p.shown(), ["+ bx"]);
        press(&mut p, KeyCode::Backspace);
        press(&mut p, KeyCode::Backspace);
        press(&mut p, KeyCode::End);
        press(&mut p, KeyCode::Up);
        press(&mut p, KeyCode::Tab);
        press(&mut p, KeyCode::Home);
        press(&mut p, KeyCode::PageDown);
        press(&mut p, KeyCode::PageUp);
        press(&mut p, KeyCode::Tab);
        assert_eq!(p.shown(), ["[x] a1", "[x] a2", "[ ] b1"]);
    }

    #[test]
    fn a_name_stops_at_the_longest_a_label_can_have() {
        let mut p = picker(&[], &[]);
        type_text(&mut p, &"x".repeat(MAX_LABEL_CHARS + 3));
        assert_eq!(p.query().chars().count(), MAX_LABEL_CHARS);
    }

    #[test]
    fn it_draws_checks_pills_and_the_row_that_creates() {
        let mut p = picker(&["bug", "type/ui"], &["bug"]);
        let screen = draw(&mut p, 60, 16, false);
        let text = screen.join("\n");
        // The heading, with `esc` at its right, and the task under it.
        let heading = screen.iter().find(|l| l.contains("Labels")).expect(&text);
        assert!(heading.trim_end().ends_with("esc"), "{text}");
        assert!(text.contains("  write docs"), "{text}");
        // Nothing typed: a faint word says what to type.
        assert!(
            text.contains(&format!("  {}", fl!("tui-hint-search"))),
            "{text}"
        );
        assert!(text.contains("  ✓  bug"), "{text}");
        assert!(text.contains("     type/ui"), "{text}");
        type_text(&mut p, "new one");
        let text = draw(&mut p, 60, 16, true).join("\n");
        assert!(text.contains("+ Create “new one”"), "{text}");
        assert!(text.contains("  new one"), "{text}");
        assert!(!text.contains(&fl!("tui-hint-search")), "{text}");
    }

    #[test]
    fn a_long_title_wraps_onto_two_lines_and_is_cut_after_them() {
        let title = "one two three four five six seven eight nine ten eleven twelve thirteen \
                     fourteen fifteen sixteen seventeen eighteen nineteen twenty";
        let labels = vec![("bug".to_string(), Rgb::new(1, 2, 3))];
        let mut p = LabelPicker::new(TaskId::now_v7(), title.into(), labels, &[]);
        let screen = draw(&mut p, 60, 20, false);
        let text = screen.join("\n");
        assert!(text.contains("  one two"), "{text}");
        assert!(text.contains('…'), "{text}");
        assert!(!text.contains("twenty"), "{text}");
    }

    #[test]
    fn the_selected_row_keeps_its_pill_s_color() {
        let mut p = picker(&["bug", "wip"], &[]);
        press(&mut p, KeyCode::Down);
        let theme = Theme::default();
        let (pill_bg, _) = theme.label_pill(Rgb::new(0xd9, 0x3f, 0x0b));
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        terminal
            .draw(|frame| {
                p.render(frame, frame.area(), theme, true);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let (y, x) = (0..12)
            .find_map(|y| {
                let row: String = (0..60).map(|x| buffer[(x, y)].symbol()).collect();
                row.find("bug").map(|at| (y, row[..at].chars().count()))
            })
            .unwrap();
        assert_eq!(buffer[(to_u16(x), y)].bg, pill_bg, "the pill's body");
        assert_eq!(
            buffer[(to_u16(x) - 3, y)].bg,
            theme.selection_bg(),
            "the row"
        );
    }

    #[test]
    fn nothing_is_selected_until_an_arrow_selects_the_first_row() {
        let theme = Theme::default();
        let selection_rows = |p: &LabelPicker| {
            let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
            terminal
                .draw(|frame| {
                    p.render(frame, frame.area(), theme, false);
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            (0..16)
                .filter(|y| buffer[(1, *y)].bg == theme.selection_bg())
                .collect::<Vec<u16>>()
        };
        let mut p = picker(&["bug", "type/ui", "wip"], &[]);
        assert!(selection_rows(&p).is_empty(), "no row is selected on open");
        type_text(&mut p, "t");
        assert!(selection_rows(&p).is_empty(), "nor after typing");
        press(&mut p, KeyCode::Backspace);
        assert_eq!(press(&mut p, KeyCode::Down), Outcome::Consumed);
        assert_eq!(selection_rows(&p).len(), 1);
        // The first arrow selected the first row: space checks it.
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.shown(), ["[x] bug", "[ ] type/ui", "[ ] wip"]);
        // `end` before any arrow selects the last row.
        let mut p = picker(&["bug", "type/ui", "wip"], &[]);
        press(&mut p, KeyCode::End);
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.shown(), ["[ ] bug", "[ ] type/ui", "[x] wip"]);
    }

    #[test]
    fn before_an_arrow_space_is_typed_even_with_nothing_typed() {
        let mut p = picker(&["bug"], &[]);
        assert_eq!(press(&mut p, KeyCode::Char(' ')), Outcome::Consumed);
        assert_eq!(p.query(), " ");
        assert!(p.change().is_empty());
    }

    #[test]
    fn before_an_arrow_tab_checks_nothing() {
        let mut p = picker(&["bug"], &[]);
        assert_eq!(press(&mut p, KeyCode::Tab), Outcome::Consumed);
        assert_eq!(p.shown(), ["[ ] bug"]);
        type_text(&mut p, "new");
        assert_eq!(press(&mut p, KeyCode::Tab), Outcome::Consumed);
        assert_eq!(p.shown(), ["+ new"], "nor creates");
        assert_eq!(p.query(), "new");
    }

    #[test]
    fn a_click_toggles_the_row_and_selects_it() {
        let mut p = picker(&["bug", "type/ui", "wip"], &["wip"]);
        p.click(1);
        assert_eq!(p.shown(), ["[ ] bug", "[x] type/ui", "[x] wip"]);
        p.click(2);
        assert_eq!(p.shown(), ["[ ] bug", "[x] type/ui", "[ ] wip"]);
        // A click is a choice: space now toggles the row clicked.
        press(&mut p, KeyCode::Char(' '));
        assert_eq!(p.shown(), ["[ ] bug", "[x] type/ui", "[x] wip"]);
        // Past the last row it does nothing.
        p.click(9);
        assert_eq!(p.shown(), ["[ ] bug", "[x] type/ui", "[x] wip"]);
        // A click on the row that creates a label creates it.
        let mut p = picker(&["bug"], &[]);
        type_text(&mut p, "new");
        p.click(0);
        assert_eq!(p.shown(), ["[ ] bug", "[x] new"]);
        // `enter` after a click only saves.
        let mut p = picker(&["bug", "type/ui"], &[]);
        type_text(&mut p, "ty");
        p.click(0);
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Submit(change(&["type/ui"], &[]))
        );
    }

    #[test]
    fn on_a_screen_too_short_for_the_input_the_cursor_stays_out_of_the_popup() {
        let mut p = picker(&["bug", "type/ui"], &[]);
        type_text(&mut p, "ty");
        // The input is the popup's fifth row (padding, heading, title and a blank above it):
        // shorter, the cursor is not put below the popup, off the screen.
        for height in 1..=4 {
            let mut terminal = Terminal::new(TestBackend::new(40, height)).unwrap();
            terminal
                .draw(|frame| {
                    p.render(frame, frame.area(), Theme::default(), false);
                })
                .unwrap();
            let cursor = terminal.get_cursor_position().unwrap();
            assert!(cursor.y < height, "{height}: {cursor:?}");
        }
        // Tall enough, the cursor follows what is typed in the input.
        let mut terminal = Terminal::new(TestBackend::new(40, 20)).unwrap();
        let mut popup = Rect::default();
        terminal
            .draw(|frame| {
                popup = p.render(frame, frame.area(), Theme::default(), false).1;
            })
            .unwrap();
        let cursor = terminal.get_cursor_position().unwrap();
        assert!(popup.contains(cursor), "{cursor:?} in {popup:?}");
    }

    /// A picker of the labels to filter by, of these names, with those in `active` checked.
    fn filter(names: &[&str], active: &[&str]) -> LabelPicker {
        let labels = names
            .iter()
            .map(|n| ((*n).to_string(), Rgb::new(0xd9, 0x3f, 0x0b)))
            .collect();
        let active: Vec<String> = active.iter().map(|a| (*a).to_string()).collect();
        LabelPicker::filter(labels, &active)
    }

    #[test]
    fn a_filter_checks_its_labels_and_enter_gives_those_checked() {
        let mut p = filter(&["bug", "type/ui", "wip"], &["wip"]);
        assert_eq!(p.purpose(), LabelPurpose::Filter);
        assert_eq!(p.shown(), ["[ ] bug", "[ ] type/ui", "[x] wip"]);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Char(' '));
        assert!(matches!(press(&mut p, KeyCode::Enter), Outcome::Submit(_)));
        assert_eq!(p.checked(), ["bug", "wip"]);
    }

    #[test]
    fn a_filter_creates_no_label() {
        let mut p = filter(&["bug"], &[]);
        type_text(&mut p, "new one");
        assert_eq!(p.shown(), Vec::<String>::new());
        let text = draw(&mut p, 60, 12, false).join("\n");
        assert!(text.contains("Filter by labels"), "{text}");
        assert!(text.contains("No match"), "{text}");
        let mut p = filter(&[], &[]);
        let text = draw(&mut p, 60, 12, false).join("\n");
        assert!(text.contains("No labels to filter by"), "{text}");
    }

    #[test]
    fn only_enter_on_a_task_s_labels_may_write() {
        let enter = key(KeyCode::Enter);
        assert!(picker(&["bug"], &[]).may_write(enter));
        assert!(!picker(&["bug"], &[]).may_write(key(KeyCode::Tab)));
        assert!(!filter(&["bug"], &[]).may_write(enter));
    }

    #[test]
    fn with_no_labels_it_says_to_type_one() {
        let mut p = picker(&[], &[]);
        let text = draw(&mut p, 60, 12, false).join("\n");
        assert!(text.contains("No labels in this project yet"), "{text}");
    }

    #[test]
    fn a_long_list_scrolls_to_keep_the_selection_in_view() {
        let names: Vec<String> = (0..30).map(|i| format!("label {i:02}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut p = picker(&names, &[]);
        press(&mut p, KeyCode::End);
        let text = draw(&mut p, 60, 10, false).join("\n");
        assert!(text.contains("label 29"), "{text}");
        assert!(!text.contains("label 00"), "{text}");
        press(&mut p, KeyCode::Home);
        let text = draw(&mut p, 60, 10, false).join("\n");
        assert!(text.contains("label 00"), "{text}");
    }

    fn draft(labels: &[&str], chosen: &[&str]) -> LabelPicker {
        let labels = labels
            .iter()
            .map(|n| ((*n).to_string(), Rgb::new(1, 2, 3)))
            .collect();
        let chosen: Vec<String> = chosen.iter().map(|n| (*n).to_string()).collect();
        LabelPicker::draft("New task".into(), labels, &chosen)
    }

    #[test]
    fn a_draft_does_not_write_and_gives_back_the_labels_checked() {
        let mut p = draft(&["bug", "docs"], &["docs"]);
        assert_eq!(p.purpose(), LabelPurpose::Draft);
        assert!(!p.may_write(key(KeyCode::Enter)));
        assert_eq!(p.checked(), ["docs"]);
        press(&mut p, KeyCode::Down);
        press(&mut p, KeyCode::Tab);
        assert_eq!(p.checked(), ["bug", "docs"]);
        assert!(matches!(press(&mut p, KeyCode::Enter), Outcome::Submit(_)));
        assert_eq!(press(&mut p, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn a_draft_can_create_a_label_and_lists_a_chosen_one_it_did_not_know() {
        let mut p = draft(&["bug"], &["older"]);
        assert_eq!(p.shown(), ["[ ] bug", "[x] older"]);
        type_text(&mut p, "fresh");
        assert_eq!(p.shown(), ["+ fresh"]);
        assert!(matches!(press(&mut p, KeyCode::Enter), Outcome::Submit(_)));
        assert_eq!(p.checked(), ["older", "fresh"]);
    }

    #[test]
    fn a_draft_follows_the_hints_of_the_task_popup() {
        let hint = |p: &mut LabelPicker| draw(p, 60, 16, false).join("\n");
        let mut p = draft(&["bug", "type/ui"], &[]);
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-draft-hint-typed")));
        type_text(&mut p, "ty");
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-draft-hint-typed")));
        press(&mut p, KeyCode::Up);
        assert!(hint(&mut p).contains(&shown_hint("tui-labels-draft-hint")));
    }
}

//! A text field: the text, its cursor, the readline keys, pastes, an optional character
//! limit, and the rows it takes in the footer, scrolled to keep the cursor in view. `Up`
//! and `Down` move by the rows the last frame drew, so they follow the wrap. It knows
//! nothing of what the text is for; `App` decides that.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::text::{Line, Span};
use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use super::Outcome;
use crate::tui::shared::at_date;
use crate::tui::shared::text::{input_positions, input_rows, to_u16};
use crate::tui::shared::theme::Theme;

/// What counts towards a [`TextInput`]'s character limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    /// All of the text.
    All,
    /// The text before a trailing `@date` word (see [`at_date`]) and the spaces before it,
    /// so that a date can still follow a title at the limit. A lone trailing `@` is left
    /// out too, as it is how such a date starts being typed.
    BeforeAtDate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextInput {
    text: String,
    /// The text it opened with.
    initial: String,
    /// Cursor position as a byte offset into `text`, always on a grapheme boundary, so
    /// that it moves and deletes by what the terminal draws as one unit.
    cursor: usize,
    /// Whether the text may hold line breaks.
    multiline: bool,
    /// The most characters the text may have, and which of them count.
    limit: Option<(usize, Count)>,
    /// First row shown, kept between frames so that the text only scrolls when the
    /// cursor reaches an edge. Each frame settles it, and [`TextInput::drawn`] keeps that.
    scroll: usize,
    /// The prompt width and the wrap width of the last frame, which `Up` and `Down` move
    /// by. Before any frame, the rows are the lines of the text.
    wrap: Option<(usize, usize)>,
    /// The column `Up` and `Down` aim for, kept while they repeat so that a short row on
    /// the way does not lose it.
    goal_column: Option<usize>,
}

/// How a frame drew a [`TextInput`], for [`TextInput::drawn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputDrawn {
    /// The first row of the text shown.
    pub first: usize,
    /// Columns the prompt takes on the first row.
    pub prompt_width: usize,
    /// Columns the text wraps at.
    pub width: usize,
}

/// A [`TextInput`] laid out for the screen.
pub struct InputLines {
    pub lines: Vec<Line<'static>>,
    /// Text cursor as (column, row) within `lines`.
    pub cursor: (u16, u16),
    /// How the text was laid out, for [`TextInput::drawn`].
    pub drawn: InputDrawn,
}

impl TextInput {
    /// A single-line field holding `text`, with the cursor at its end and no limit.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            initial: text.to_string(),
            cursor: text.len(),
            multiline: false,
            limit: None,
            scroll: 0,
            wrap: None,
            goal_column: None,
        }
    }

    /// The same field, taking line breaks.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    /// The same field, holding at most `max` characters, counted as `count` says.
    pub fn limited(mut self, max: usize, count: Count) -> Self {
        self.limit = Some((max, count));
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Cursor position as a byte offset.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Puts `text` in the field, with the cursor at its end. The text it opened with stays.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.scroll = 0;
        self.goal_column = None;
    }

    /// Empties the field as if it had opened empty.
    pub fn clear(&mut self) {
        self.text.clear();
        self.initial.clear();
        self.cursor = 0;
        self.scroll = 0;
        self.goal_column = None;
    }

    /// Whether `key` adds a line. Shift only arrives on terminals that report it.
    pub fn is_new_line(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter
            && self.multiline
            && key
                .modifiers
                .intersects(KeyModifiers::SHIFT | KeyModifiers::ALT)
    }

    /// Esc cancels and Enter submits the text, trimmed: only its end when it is
    /// multiline, as indentation and inner blank lines are Markdown. An Enter that adds
    /// a line types it, and one on a text over the limit does nothing, so that the text
    /// is not lost. Other keys edit the text (see `edit`).
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<String> {
        if !matches!(key.code, KeyCode::Up | KeyCode::Down) {
            self.goal_column = None;
        }
        match key.code {
            KeyCode::Esc => Outcome::Cancel,
            KeyCode::Enter if self.is_new_line(key) => {
                self.insert("\n");
                Outcome::Consumed
            }
            KeyCode::Enter if self.over_limit() => Outcome::Consumed,
            KeyCode::Enter if self.multiline => Outcome::Submit(self.text.trim_end().to_string()),
            KeyCode::Enter => Outcome::Submit(self.text.trim().to_string()),
            _ if self.edit(key) => Outcome::Consumed,
            _ => Outcome::Ignored,
        }
    }

    /// The most characters the text may have, if it has a limit.
    pub fn limit(&self) -> Option<usize> {
        self.limit.map(|(max, _)| max)
    }

    /// Characters typed so far that count towards the limit, if there is one.
    pub fn counted_chars(&self) -> Option<usize> {
        self.limit
            .map(|(_, count)| self.counted(count).chars().count())
    }

    /// Whether the text is over its limit, which typing cannot reach: only an older text
    /// edited down can still be over. The text it opened with may predate the limit, so
    /// that one passes. A trailing `@date` is not part of a [`Count::BeforeAtDate`] text.
    pub fn over_limit(&self) -> bool {
        self.limit.is_some_and(|(max, count)| {
            let text = self.sent(count).trim();
            text.chars().count() > max && text != self.initial
        })
    }

    /// Inserts pasted text at the cursor. A multiline field keeps it as it is, line
    /// breaks included. Otherwise it goes on one line, cut to the room left: runs of
    /// whitespace become one space, which keeps a word pasted between two others apart
    /// from them, and only line breaks at the ends go, as copying a line adds them.
    pub fn paste(&mut self, text: &str) {
        self.goal_column = None;
        if self.multiline {
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            self.insert(&text);
            return;
        }
        let mut line = String::new();
        for c in text.trim_matches(['\r', '\n']).chars() {
            if c.is_whitespace() {
                if !line.ends_with(' ') {
                    line.push(' ');
                }
            } else {
                line.push(c);
            }
        }
        self.insert_within_limit(&line);
    }

    /// Moves the cursor to where a click landed: `row` of the rows the last frame showed
    /// and `column` of the text after the margin (the prompt's columns count on the first
    /// row). Past the end of a row it goes to its end; past the last row, to the end of the
    /// text; on the prompt, to the start.
    pub fn click(&mut self, row: usize, column: usize) {
        let (start, width) = self.wrap.unwrap_or((0, usize::MAX));
        let positions = input_positions(&self.text, start, width);
        let target = self.scroll + row;
        let on_row = || positions.iter().filter(|p| p.1 == target);
        self.cursor = on_row()
            .rfind(|p| p.2 <= column)
            .or_else(|| on_row().next())
            .map_or(self.text.len(), |p| p.0);
        self.goal_column = None;
    }

    /// Takes in how the frame that drew it laid it out (see [`TextInput::lines`]): the
    /// first row it showed, and the wrap that `Up` and `Down` then move by.
    pub fn drawn(&mut self, drawn: InputDrawn) {
        self.scroll = drawn.first;
        self.wrap = Some((drawn.prompt_width, drawn.width));
    }

    /// The text after `prompt` (`prompt_width` columns wide), wrapped at `width` columns.
    /// Every row starts with a one-column margin. Past `max_rows` it shows the rows
    /// around the cursor, with `…` in the margin next to hidden ones, moved from the last
    /// frame's only as far as the cursor needs.
    pub fn lines(
        &self,
        prompt: Vec<Span<'static>>,
        prompt_width: usize,
        width: usize,
        max_rows: usize,
        theme: Theme,
    ) -> InputLines {
        let layout = input_rows(&self.text, prompt_width, self.cursor, width);
        let total = layout.rows.len();
        let visible = total.min(max_rows);
        let first = scroll_to_cursor(self.scroll, layout.cursor_row, total, visible);

        let mut prompt = Some(prompt);
        let lines = layout
            .rows
            .into_iter()
            .enumerate()
            .skip(first)
            .take(visible)
            .map(|(row, text)| {
                let hidden = (row == first && first > 0)
                    || (row + 1 == first + visible && first + visible < total);
                let margin = if hidden { "…" } else { " " };
                let mut spans = vec![Span::styled(margin, theme.dim())];
                if row == 0
                    && let Some(prompt) = prompt.take()
                {
                    spans.extend(prompt);
                }
                spans.push(Span::raw(text));
                Line::from(spans)
            })
            .collect();
        InputLines {
            lines,
            cursor: (
                to_u16(1 + layout.cursor_column),
                to_u16(layout.cursor_row - first),
            ),
            drawn: InputDrawn {
                first,
                prompt_width,
                width,
            },
        }
    }

    /// The part of the text that counts towards the limit, as `count` says.
    fn counted(&self, count: Count) -> &str {
        match count {
            Count::All => &self.text,
            Count::BeforeAtDate => {
                let end = at_date::at_word_start(&self.text).unwrap_or(self.text.len());
                self.text[..end].trim_end()
            }
        }
    }

    /// The text Enter sends, untrimmed, as far as the limit goes: as `counted`, but a
    /// lone trailing `@` stays in it, as `at_date::split_due` keeps it.
    fn sent(&self, count: Count) -> &str {
        match (count, at_date::due_suffix_start(&self.text)) {
            (Count::BeforeAtDate, Some(start)) => &self.text[..start],
            _ => &self.text,
        }
    }

    /// Inserts `text` at the cursor, which ends up after it, or after the grapheme it
    /// joins if it ends in the middle of one (a trailing zero-width joiner, say).
    fn insert(&mut self, text: &str) {
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
        if !is_boundary(&self.text, self.cursor) {
            self.cursor = next_boundary(&self.text, self.cursor);
        }
    }

    /// Byte offsets where the cursor's line starts and ends. A line break of `\r\n` is
    /// one grapheme, so the end is before its `\r`.
    fn line_bounds(&self) -> (usize, usize) {
        let start = self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1);
        let end = self.text[self.cursor..]
            .find('\n')
            .map_or(self.text.len(), |i| self.cursor + i);
        let end = if self.text[..end].ends_with('\r') && end < self.text.len() {
            end - 1
        } else {
            end
        };
        (start, end.max(start))
    }

    /// Moves the cursor to the previous or next row, as the last frame wrapped the text,
    /// to the last position on it at or before the goal column (the cursor's when the
    /// moves started), or to its first if none is. From the first row `Up` goes to the
    /// start of the text, and from the last `Down` to its end.
    fn move_row(&mut self, down: bool) {
        let (start, width) = self.wrap.unwrap_or((0, usize::MAX));
        let positions = input_positions(&self.text, start, width);
        let here = positions
            .partition_point(|p| p.0 <= self.cursor)
            .saturating_sub(1);
        let (_, row, column) = positions[here];
        let goal = *self.goal_column.get_or_insert(column);
        let (first_row, last_row) = (positions[0].1, positions[positions.len() - 1].1);
        self.cursor = if !down && row == first_row {
            0
        } else if down && row == last_row {
            self.text.len()
        } else {
            let target = if down { row + 1 } else { row - 1 };
            let on_row = || positions.iter().filter(|p| p.1 == target);
            on_row()
                .rfind(|p| p.2 <= goal)
                .or_else(|| on_row().next())
                .map_or(self.cursor, |p| p.0)
        };
    }

    /// Inserts at the cursor as much of `text` as the limit allows: the longest start of
    /// it that keeps the text within the limit, or at least no longer than it was, so an
    /// older text over the limit can still be edited down. Where it goes matters, since
    /// chars typed into a trailing `@date` do not count. Without a limit it takes
    /// everything.
    fn insert_within_limit(&mut self, text: &str) {
        let (Some(limit), Some(before)) = (self.limit(), self.counted_chars()) else {
            self.insert(text);
            return;
        };
        let at = self.cursor;
        // Where each start of `text` that does not split a grapheme ends. Nothing typed
        // into a title gets near `2 * limit` of them, and it keeps the scan short.
        let ends: Vec<usize> = (text.grapheme_indices(true))
            .map(|(i, g)| i + g.len())
            .take(2 * limit)
            .collect();
        let original = std::mem::take(&mut self.text);
        let mut fits = 0;
        for &end in ends.iter().rev() {
            self.text = format!("{}{}{}", &original[..at], &text[..end], &original[at..]);
            let after = self.counted_chars().unwrap_or(0);
            if after <= limit || after <= before {
                fits = end;
                break;
            }
        }
        self.text = original;
        self.insert(&text[..fits]);
    }

    /// Moves the cursor: `Left` and `Right` by a grapheme, `Home` and `End` (and
    /// Ctrl-A, Ctrl-E) to the start and end of its line, `Ctrl+Home` and `Ctrl+End` to
    /// the start and end of the text, and `Up` and `Down` by a row (see `move_row`).
    /// Returns false for keys that do not move it.
    fn navigate(&mut self, key: KeyEvent) -> bool {
        let len = self.text.len();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Char('a') if ctrl && !alt => self.cursor = self.line_bounds().0,
            KeyCode::Char('e') if ctrl && !alt => self.cursor = self.line_bounds().1,
            KeyCode::Left => self.cursor = prev_boundary(&self.text, self.cursor),
            KeyCode::Right => self.cursor = next_boundary(&self.text, self.cursor),
            KeyCode::Home if ctrl => self.cursor = 0,
            KeyCode::End if ctrl => self.cursor = len,
            KeyCode::Home => self.cursor = self.line_bounds().0,
            KeyCode::End => self.cursor = self.line_bounds().1,
            KeyCode::Up | KeyCode::Down => self.move_row(key.code == KeyCode::Down),
            _ => return false,
        }
        true
    }

    /// Basic line editing, with the usual readline bindings: Ctrl-U clear, Ctrl-K
    /// delete to the end and Ctrl-W delete the word before the cursor, and the keys
    /// that move the cursor (see `navigate`). Other Ctrl or Alt chars are ignored.
    /// Returns false for keys it does not handle.
    fn edit(&mut self, key: KeyEvent) -> bool {
        if self.navigate(key) {
            return true;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            // AltGr arrives as Ctrl+Alt on Windows and types a char, so only
            // Ctrl or Alt alone makes a command.
            KeyCode::Char(c) if ctrl && !alt => match c {
                'u' => {
                    let (start, end) = self.line_bounds();
                    self.text.replace_range(start..end, "");
                    self.cursor = start;
                }
                'k' => {
                    let end = self.line_bounds().1;
                    self.text.replace_range(self.cursor..end, "");
                }
                'j' if self.multiline => self.insert("\n"),
                'w' => self.delete_word_before_cursor(),
                _ => {}
            },
            KeyCode::Char(_) if alt && !ctrl => {}
            KeyCode::Char(c) => self.insert_within_limit(c.encode_utf8(&mut [0; 4])),
            KeyCode::Backspace if self.cursor > 0 => {
                let start = prev_boundary(&self.text, self.cursor);
                self.text.replace_range(start..self.cursor, "");
                self.cursor = start;
            }
            KeyCode::Delete if self.cursor < self.text.len() => {
                let end = next_boundary(&self.text, self.cursor);
                self.text.replace_range(self.cursor..end, "");
            }
            KeyCode::Backspace | KeyCode::Delete => {}
            _ => return false,
        }
        true
    }

    /// Deletes the whitespace before the cursor, then the word before that.
    fn delete_word_before_cursor(&mut self) {
        let before = self.text[..self.cursor].trim_end_matches(char::is_whitespace);
        let word = before.trim_end_matches(|c: char| !c.is_whitespace());
        let start = if is_boundary(&self.text, word.len()) {
            word.len()
        } else {
            next_boundary(&self.text, word.len())
        };
        self.text.replace_range(start..self.cursor, "");
        self.cursor = start;
    }
}

/// Whether byte `at` of `text` is between two graphemes.
fn is_boundary(text: &str, at: usize) -> bool {
    GraphemeCursor::new(at, text.len(), true)
        .is_boundary(text, 0)
        .unwrap_or(true)
}

/// The grapheme boundary before byte `at` of `text`, or 0.
fn prev_boundary(text: &str, at: usize) -> usize {
    GraphemeCursor::new(at, text.len(), true)
        .prev_boundary(text, 0)
        .ok()
        .flatten()
        .unwrap_or(0)
}

/// The grapheme boundary after byte `at` of `text`, or its end.
fn next_boundary(text: &str, at: usize) -> usize {
    GraphemeCursor::new(at, text.len(), true)
        .next_boundary(text, 0)
        .ok()
        .flatten()
        .unwrap_or(text.len())
}

/// First row to show of an input with `visible` rows on screen. Starts from the
/// previous frame's and moves only as far as needed to keep the cursor in view.
fn scroll_to_cursor(previous: usize, cursor_row: usize, total: usize, visible: usize) -> usize {
    previous
        .min(total - visible)
        .min(cursor_row)
        .max((cursor_row + 1).saturating_sub(visible))
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    fn press(field: &mut TextInput, code: KeyCode) -> Outcome<String> {
        field.handle_key(key(code))
    }

    fn type_text(field: &mut TextInput, text: &str) {
        for c in text.chars() {
            assert_eq!(press(field, KeyCode::Char(c)), Outcome::Consumed, "{c}");
        }
    }

    fn shown(field: &TextInput) -> (&str, usize) {
        (field.text(), field.cursor())
    }

    /// The text of each line, margin included.
    fn texts(lines: &InputLines) -> Vec<String> {
        lines
            .lines
            .iter()
            .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    #[test]
    fn opens_with_the_cursor_at_the_end_and_no_limit() {
        let field = TextInput::new("añ😀");
        assert_eq!(shown(&field), ("añ😀", 7));
        assert_eq!((field.limit(), field.counted_chars()), (None, None));
        assert!(!field.over_limit());
    }

    #[test]
    fn typing_inserts_at_the_cursor_multibyte_chars_included() {
        let mut field = TextInput::new("");
        type_text(&mut field, "añ😀b");
        assert_eq!(shown(&field), ("añ😀b", 8));
        press(&mut field, KeyCode::Left);
        press(&mut field, KeyCode::Left);
        type_text(&mut field, "x");
        assert_eq!(shown(&field), ("añx😀b", 4));
    }

    #[test]
    fn the_arrows_home_and_end_stop_at_the_ends() {
        let mut field = TextInput::new("abc");
        assert_eq!(press(&mut field, KeyCode::Right), Outcome::Consumed);
        assert_eq!(field.cursor(), 3);
        assert_eq!(press(&mut field, KeyCode::Home), Outcome::Consumed);
        assert_eq!(field.cursor(), 0);
        assert_eq!(press(&mut field, KeyCode::Left), Outcome::Consumed);
        assert_eq!(field.cursor(), 0);
        press(&mut field, KeyCode::Right);
        assert_eq!(field.cursor(), 1);
        assert_eq!(press(&mut field, KeyCode::End), Outcome::Consumed);
        assert_eq!(field.cursor(), 3);
    }

    #[test]
    fn backspace_and_delete_do_nothing_past_the_ends() {
        let mut field = TextInput::new("añ");
        assert_eq!(press(&mut field, KeyCode::Delete), Outcome::Consumed);
        assert_eq!(shown(&field), ("añ", 3));
        assert_eq!(press(&mut field, KeyCode::Backspace), Outcome::Consumed);
        assert_eq!(shown(&field), ("a", 1));
        press(&mut field, KeyCode::Home);
        assert_eq!(press(&mut field, KeyCode::Backspace), Outcome::Consumed);
        assert_eq!(shown(&field), ("a", 0));
        assert_eq!(press(&mut field, KeyCode::Delete), Outcome::Consumed);
        assert_eq!(shown(&field), ("", 0));
    }

    #[test]
    fn readline_bindings_edit_the_line() {
        let mut field = TextInput::new("one two three");
        assert_eq!(field.handle_key(ctrl('w')), Outcome::Consumed);
        assert_eq!(shown(&field), ("one two ", 8));
        // The spaces before the cursor go with the word before them.
        field.handle_key(ctrl('w'));
        assert_eq!(shown(&field), ("one ", 4));
        type_text(&mut field, "xyz");
        field.handle_key(ctrl('a'));
        assert_eq!(field.cursor(), 0);
        field.handle_key(ctrl('e'));
        assert_eq!(field.cursor(), 7);
        press(&mut field, KeyCode::Home);
        press(&mut field, KeyCode::Right);
        field.handle_key(ctrl('k'));
        assert_eq!(shown(&field), ("o", 1));
        field.handle_key(ctrl('u'));
        assert_eq!(shown(&field), ("", 0));
        // At the start there is no word to delete.
        assert_eq!(field.handle_key(ctrl('w')), Outcome::Consumed);
        assert_eq!(shown(&field), ("", 0));
    }

    #[test]
    fn readline_bindings_act_on_the_cursors_line_when_multiline() {
        let mut field = TextInput::new("ab\ncde\nf").multiline();
        press(&mut field, KeyCode::Up);
        assert_eq!(field.cursor(), 4);
        field.handle_key(ctrl('e'));
        assert_eq!(field.cursor(), 6);
        field.handle_key(ctrl('a'));
        assert_eq!(field.cursor(), 3);
        press(&mut field, KeyCode::End);
        assert_eq!(field.cursor(), 6);
        press(&mut field, KeyCode::Home);
        assert_eq!(field.cursor(), 3);
        press(&mut field, KeyCode::Right);
        field.handle_key(ctrl('k'));
        assert_eq!(shown(&field), ("ab\nc\nf", 4));
        field.handle_key(ctrl('u'));
        assert_eq!(shown(&field), ("ab\n\nf", 3));
        field.handle_key(ctrl('w'));
        assert_eq!(shown(&field), ("\nf", 0));
    }

    #[test]
    fn ctrl_or_alt_alone_ignore_a_char_but_altgr_types_it() {
        let mut field = TextInput::new("");
        assert_eq!(field.handle_key(ctrl('x')), Outcome::Consumed);
        let alt = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT);
        assert_eq!(field.handle_key(alt), Outcome::Consumed);
        assert_eq!(shown(&field), ("", 0));
        let altgr = KeyEvent::new(
            KeyCode::Char('@'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        );
        assert_eq!(field.handle_key(altgr), Outcome::Consumed);
        assert_eq!(shown(&field), ("@", 1));
        // Shift arrives with the capital it types.
        let shift = KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT);
        field.handle_key(shift);
        assert_eq!(field.text(), "@A");
    }

    #[test]
    fn esc_cancels_and_enter_submits_the_text_trimmed() {
        let mut field = TextInput::new("  call Ana  ");
        assert_eq!(press(&mut field, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(field.text(), "  call Ana  ");
        assert_eq!(
            press(&mut field, KeyCode::Enter),
            Outcome::Submit("call Ana".into())
        );
        let mut empty = TextInput::new(" ");
        assert_eq!(
            press(&mut empty, KeyCode::Enter),
            Outcome::Submit(String::new())
        );
    }

    #[test]
    fn enter_trims_only_the_end_of_a_multiline_text() {
        let mut field = TextInput::new("  - one\n\n  - two \n\n").multiline();
        assert_eq!(
            press(&mut field, KeyCode::Enter),
            Outcome::Submit("  - one\n\n  - two".into())
        );
    }

    #[test]
    fn shift_alt_enter_and_ctrl_j_add_a_line_only_when_multiline() {
        let shift = KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT);
        let alt = KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT);
        let mut notes = TextInput::new("a").multiline();
        assert!(notes.is_new_line(shift) && notes.is_new_line(alt));
        assert!(!notes.is_new_line(key(KeyCode::Enter)));
        assert!(!notes.is_new_line(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::SHIFT)));
        assert_eq!(notes.handle_key(shift), Outcome::Consumed);
        assert_eq!(notes.handle_key(alt), Outcome::Consumed);
        assert_eq!(notes.handle_key(ctrl('j')), Outcome::Consumed);
        assert_eq!(shown(&notes), ("a\n\n\n", 4));

        let mut title = TextInput::new("a");
        assert!(!title.is_new_line(shift));
        assert_eq!(title.handle_key(ctrl('j')), Outcome::Consumed);
        assert_eq!(title.text(), "a");
        assert_eq!(title.handle_key(shift), Outcome::Submit("a".into()));
    }

    #[test]
    fn up_and_down_move_between_lines_keeping_the_column() {
        let mut field = TextInput::new("long line\nab\nlonger line").multiline();
        assert_eq!(field.cursor(), 24);
        // A shorter line takes the cursor to its end.
        assert_eq!(press(&mut field, KeyCode::Up), Outcome::Consumed);
        assert_eq!(field.cursor(), 12);
        // Past it, the column it started from is kept, as far as the line goes.
        press(&mut field, KeyCode::Up);
        assert_eq!(field.cursor(), 9);
        // The first line goes to the start of the text.
        assert_eq!(press(&mut field, KeyCode::Up), Outcome::Consumed);
        assert_eq!(field.cursor(), 0);
        press(&mut field, KeyCode::Down);
        assert_eq!(field.cursor(), 12);
        press(&mut field, KeyCode::Down);
        assert_eq!(field.cursor(), 24);
        // The last line goes to the end of the text.
        press(&mut field, KeyCode::Home);
        press(&mut field, KeyCode::Right);
        assert_eq!(press(&mut field, KeyCode::Down), Outcome::Consumed);
        assert_eq!(field.cursor(), 24);
    }

    const FAMILY: &str = "👨\u{200d}👩\u{200d}👧";

    #[test]
    fn backspace_deletes_a_whole_grapheme() {
        let mut field = TextInput::new(&format!("a{FAMILY}"));
        press(&mut field, KeyCode::Backspace);
        assert_eq!(shown(&field), ("a", 1));
    }

    #[test]
    fn delete_deletes_a_whole_grapheme() {
        let mut field = TextInput::new(&format!("{FAMILY}a"));
        press(&mut field, KeyCode::Home);
        press(&mut field, KeyCode::Delete);
        assert_eq!(shown(&field), ("a", 0));
    }

    #[test]
    fn left_steps_over_a_combining_accent() {
        let mut field = TextInput::new("e\u{301}x");
        press(&mut field, KeyCode::Left);
        press(&mut field, KeyCode::Left);
        assert_eq!(field.cursor(), 0);
    }

    #[test]
    fn right_steps_over_an_emoji_sequence() {
        let mut field = TextInput::new(&format!("{FAMILY}a"));
        press(&mut field, KeyCode::Home);
        press(&mut field, KeyCode::Right);
        assert_eq!(field.cursor(), FAMILY.len());
    }

    #[test]
    fn a_paste_cut_at_the_limit_never_splits_a_grapheme() {
        let mut field = TextInput::new("").limited(5, Count::All);
        field.paste(&format!("ab{FAMILY}"));
        assert_eq!(shown(&field), ("ab", 2));
    }

    #[test]
    fn a_joiner_typed_before_an_emoji_leaves_the_cursor_after_the_joined_grapheme() {
        let mut field = TextInput::new("👨👩");
        press(&mut field, KeyCode::Left);
        type_text(&mut field, "\u{200d}");
        assert_eq!(field.cursor(), field.text().len());
    }

    /// `field` as drawn after a three-column prompt, wrapped at ten columns.
    fn drawn(mut field: TextInput) -> TextInput {
        field.drawn(InputDrawn {
            first: 0,
            prompt_width: 3,
            width: 10,
        });
        field
    }

    #[test]
    fn a_click_puts_the_cursor_where_it_lands_on_the_rows_the_last_frame_drew() {
        // Rows: "P: hello " / "world " / "日本語x".
        let mut field = drawn(TextInput::new("hello world 日本語x"));
        // On the first row the prompt's columns count: column 4 is the "e".
        field.click(0, 4);
        assert_eq!(field.cursor(), 1);
        // On the prompt, the start.
        field.click(0, 1);
        assert_eq!(field.cursor(), 0);
        // Column 2 of the second row is the "r".
        field.click(1, 2);
        assert_eq!(field.cursor(), 8);
        // Past the end of a row, its last position; past the last row, the end of the text.
        field.click(1, 9);
        assert_eq!(field.cursor(), 11);
        field.click(5, 0);
        assert_eq!(field.cursor(), field.text().len());
    }

    #[test]
    fn up_and_down_move_by_the_rows_the_last_frame_drew() {
        // Rows: "P: hello " / "world " / "日本語x", where "x" is at column 6.
        let text = "hello world 日本語x";
        for field in [TextInput::new(text), TextInput::new(text).multiline()] {
            let mut field = drawn(field);
            press(&mut field, KeyCode::Left);
            assert_eq!(field.cursor(), 21);
            // Column 6 is past the end of "world ": the last position before it.
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 11);
            // On the first row, the prompt counts: column 6 is the second "l".
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 3);
            press(&mut field, KeyCode::Down);
            assert_eq!(field.cursor(), 11);
            press(&mut field, KeyCode::Down);
            assert_eq!(field.cursor(), 21);

            // From "日" (column 0): nothing on the first row is that far left, as the
            // prompt takes it, so it goes to the first position.
            for _ in 0..3 {
                press(&mut field, KeyCode::Left);
            }
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 6);
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 0);
            press(&mut field, KeyCode::Down);
            press(&mut field, KeyCode::Down);
            assert_eq!(field.cursor(), 12);
        }
    }

    #[test]
    fn up_on_the_first_row_and_down_on_the_last_go_to_the_ends() {
        for field in [
            TextInput::new("hello world"),
            TextInput::new("hello world").multiline(),
        ] {
            let mut field = drawn(field);
            press(&mut field, KeyCode::Left);
            press(&mut field, KeyCode::Down);
            assert_eq!(field.cursor(), 11);
            press(&mut field, KeyCode::Up);
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 0);
        }
        // Before any frame, a line is a row.
        let mut title = TextInput::new("hello world");
        assert_eq!(press(&mut title, KeyCode::Up), Outcome::Consumed);
        assert_eq!(title.cursor(), 0);
        assert_eq!(press(&mut title, KeyCode::Down), Outcome::Consumed);
        assert_eq!(title.cursor(), 11);
    }

    #[test]
    fn other_keys_and_pastes_forget_the_column_up_and_down_keep() {
        let start = || {
            let mut field = TextInput::new("abcdef\nab\nabcdef").multiline();
            press(&mut field, KeyCode::Left);
            press(&mut field, KeyCode::Up);
            assert_eq!(field.cursor(), 9);
            field
        };
        // Kept: the long line gets the column back.
        let mut field = start();
        press(&mut field, KeyCode::Up);
        assert_eq!(field.cursor(), 5);
        // Typing, Left or Home make the cursor's column the one to keep.
        let mut typed = start();
        type_text(&mut typed, "x");
        press(&mut typed, KeyCode::Up);
        assert_eq!(typed.cursor(), 3);
        let mut left = start();
        press(&mut left, KeyCode::Left);
        press(&mut left, KeyCode::Up);
        assert_eq!(left.cursor(), 1);
        let mut home = start();
        press(&mut home, KeyCode::Home);
        press(&mut home, KeyCode::Up);
        assert_eq!(home.cursor(), 0);
        let mut pasted = start();
        pasted.paste("y");
        press(&mut pasted, KeyCode::Up);
        assert_eq!(pasted.cursor(), 3);
    }

    #[test]
    fn ctrl_home_and_ctrl_end_go_to_the_ends_of_the_text() {
        let mut field = TextInput::new("ab\ncd\nef").multiline();
        press(&mut field, KeyCode::Up);
        assert_eq!(field.cursor(), 5);
        let ctrl_key = |code| KeyEvent::new(code, KeyModifiers::CONTROL);
        assert_eq!(field.handle_key(ctrl_key(KeyCode::Home)), Outcome::Consumed);
        assert_eq!(field.cursor(), 0);
        assert_eq!(field.handle_key(ctrl_key(KeyCode::End)), Outcome::Consumed);
        assert_eq!(field.cursor(), 8);
        // Without Ctrl, they keep to the line.
        press(&mut field, KeyCode::Up);
        press(&mut field, KeyCode::Home);
        assert_eq!(field.cursor(), 3);
    }

    #[test]
    fn keys_it_does_not_handle_are_ignored() {
        let mut field = TextInput::new("ab");
        for code in [
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Tab,
            KeyCode::F(1),
        ] {
            assert_eq!(press(&mut field, code), Outcome::Ignored, "{code:?}");
        }
        assert_eq!(shown(&field), ("ab", 2));
        let mut notes = TextInput::new("ab").multiline();
        assert_eq!(press(&mut notes, KeyCode::Tab), Outcome::Ignored);
    }

    #[test]
    fn typing_stops_at_the_limit() {
        let mut field = TextInput::new("").limited(5, Count::All);
        type_text(&mut field, "abcdefg");
        assert_eq!(shown(&field), ("abcde", 5));
        assert_eq!((field.counted_chars(), field.limit()), (Some(5), Some(5)));
        press(&mut field, KeyCode::Home);
        type_text(&mut field, "x");
        assert_eq!(shown(&field), ("abcde", 0));
        assert!(!field.over_limit());
    }

    #[test]
    fn a_paste_is_cut_to_the_room_left() {
        let mut field = TextInput::new("ab").limited(5, Count::All);
        field.paste("cdefgh");
        assert_eq!(shown(&field), ("abcde", 5));
        let mut unlimited = TextInput::new("ab");
        unlimited.paste(&"x".repeat(1000));
        assert_eq!(unlimited.text().len(), 1002);
    }

    #[test]
    fn a_text_that_opened_over_the_limit_can_shrink_but_not_grow() {
        let mut field = TextInput::new("abcdefgh").limited(5, Count::All);
        // As it opened, it passes: it may predate the limit.
        assert!(!field.over_limit());
        type_text(&mut field, "x");
        assert_eq!(field.text(), "abcdefgh");
        press(&mut field, KeyCode::Backspace);
        type_text(&mut field, "x");
        assert_eq!(field.text(), "abcdefg");
        assert!(field.over_limit());
        // Kept open, so that the text is not lost.
        assert_eq!(press(&mut field, KeyCode::Enter), Outcome::Consumed);
        press(&mut field, KeyCode::Backspace);
        press(&mut field, KeyCode::Backspace);
        assert!(!field.over_limit());
        assert_eq!(
            press(&mut field, KeyCode::Enter),
            Outcome::Submit("abcde".into())
        );
        // Unchanged, it goes as it is.
        let mut older = TextInput::new("abcdefgh").limited(5, Count::All);
        assert_eq!(
            press(&mut older, KeyCode::Enter),
            Outcome::Submit("abcdefgh".into())
        );
    }

    #[test]
    fn the_limit_counts_the_trimmed_text_enter_sends() {
        let field = TextInput::new("").limited(5, Count::All);
        let mut spaced = field.clone();
        spaced.set_text("  abcde  ");
        assert!(!spaced.over_limit());
        let mut over = field;
        over.set_text("  abcdef  ");
        assert!(over.over_limit());
    }

    #[test]
    fn a_trailing_at_date_does_not_count() {
        let mut field = TextInput::new("").limited(5, Count::BeforeAtDate);
        type_text(&mut field, "abcde @tomorrow");
        assert_eq!(field.text(), "abcde @tomorrow");
        assert_eq!(field.counted_chars(), Some(5));
        assert!(!field.over_limit());
        assert_eq!(
            press(&mut field, KeyCode::Enter),
            Outcome::Submit("abcde @tomorrow".into())
        );
        // Typed into the title, the chars count again.
        let mut field = TextInput::new("abcde @fri").limited(5, Count::BeforeAtDate);
        for _ in 0..5 {
            press(&mut field, KeyCode::Left);
        }
        type_text(&mut field, "x");
        assert_eq!(field.text(), "abcde @fri");
    }

    #[test]
    fn a_lone_trailing_at_is_not_counted_but_is_sent() {
        let mut field = TextInput::new("").limited(5, Count::BeforeAtDate);
        type_text(&mut field, "abcde @");
        assert_eq!(field.counted_chars(), Some(5));
        // Enter would send it as part of the title, which is then too long.
        assert!(field.over_limit());
        assert_eq!(press(&mut field, KeyCode::Enter), Outcome::Consumed);
    }

    #[test]
    fn an_at_inside_a_word_counts() {
        let field = TextInput::new("mail a@b.com").limited(100, Count::BeforeAtDate);
        assert_eq!(field.counted_chars(), Some(12));
        let mut all = TextInput::new("").limited(5, Count::All);
        type_text(&mut all, "abc @x");
        assert_eq!(all.text(), "abc @");
        assert_eq!(all.counted_chars(), Some(5));
    }

    #[test]
    fn a_date_can_be_pasted_after_a_title_at_the_limit() {
        let mut field = TextInput::new("abcde").limited(5, Count::BeforeAtDate);
        // As long as the scan of a paste goes: twice the limit.
        field.paste(" @tomorrow");
        assert_eq!(field.text(), "abcde @tomorrow");
        assert_eq!(field.counted_chars(), Some(5));
    }

    #[test]
    fn a_paste_on_one_line_joins_lines_and_runs_of_whitespace() {
        let mut field = TextInput::new("ab");
        field.paste("\r\n one\n\ttwo  three \n");
        assert_eq!(shown(&field), ("ab one two three ", 17));
        press(&mut field, KeyCode::Home);
        field.paste("x");
        assert_eq!(shown(&field), ("xab one two three ", 1));
    }

    #[test]
    fn a_multiline_paste_keeps_its_line_breaks() {
        let mut field = TextInput::new("").multiline();
        field.paste("a\r\nb\rc\n  d");
        assert_eq!(shown(&field), ("a\nb\nc\n  d", 9));
    }

    #[test]
    fn set_text_keeps_what_it_opened_with_and_clear_does_not() {
        let mut field = TextInput::new("abcdefgh").limited(5, Count::All);
        field.scroll = 3;
        field.set_text("abcdefg");
        assert_eq!(shown(&field), ("abcdefg", 7));
        assert_eq!(field.scroll, 0);
        assert!(field.over_limit());
        field.set_text("abcdefgh");
        assert!(!field.over_limit());

        field.scroll = 3;
        field.clear();
        assert_eq!(shown(&field), ("", 0));
        assert_eq!(field.scroll, 0);
        field.paste("abcdefgh");
        assert_eq!(field.text(), "abcde");
    }

    #[test]
    fn lines_wrap_the_text_after_the_prompt() {
        let field = TextInput::new("hello world");
        let shown = field.lines(vec![Span::raw("P: ")], 3, 10, 5, Theme::default());
        assert_eq!(texts(&shown), [" P: hello ", " world"]);
        assert_eq!(shown.cursor, (6, 1));
        assert_eq!(shown.lines[0].spans[0].style, Theme::default().dim());

        let mut field = field;
        press(&mut field, KeyCode::Home);
        assert_eq!(
            field
                .lines(vec![Span::raw("P: ")], 3, 10, 5, Theme::default())
                .cursor,
            (4, 0)
        );
    }

    #[test]
    fn lines_past_max_rows_show_the_rows_around_the_cursor() {
        let mut field = TextInput::new("a\nb\nc\nd\ne").multiline();
        // Each frame keeps the scroll it settled, as `App::drawn` does.
        let lines = |field: &mut TextInput| {
            let shown = field.lines(Vec::new(), 0, 10, 2, Theme::default());
            field.drawn(shown.drawn);
            (texts(&shown), shown.cursor)
        };
        assert_eq!(lines(&mut field), (vec!["…d".into(), " e".into()], (2, 1)));
        // The rows only scroll once the cursor reaches an edge.
        press(&mut field, KeyCode::Up);
        assert_eq!(lines(&mut field), (vec!["…d".into(), " e".into()], (2, 0)));
        press(&mut field, KeyCode::Up);
        assert_eq!(lines(&mut field), (vec!["…c".into(), "…d".into()], (2, 0)));
        press(&mut field, KeyCode::Down);
        assert_eq!(lines(&mut field), (vec!["…c".into(), "…d".into()], (2, 1)));
        for _ in 0..3 {
            press(&mut field, KeyCode::Up);
        }
        assert_eq!(lines(&mut field), (vec![" a".into(), "…b".into()], (2, 0)));
        // A taller footer shows it all.
        let all = field.lines(Vec::new(), 0, 10, 9, Theme::default());
        assert_eq!(texts(&all), [" a", " b", " c", " d", " e"]);
    }

    #[test]
    fn scroll_to_cursor_moves_only_as_far_as_the_cursor_needs() {
        assert_eq!(scroll_to_cursor(0, 0, 1, 1), 0);
        // The cursor below the rows shown pulls them down…
        assert_eq!(scroll_to_cursor(5, 9, 10, 3), 7);
        // …above them, up…
        assert_eq!(scroll_to_cursor(5, 2, 10, 3), 2);
        // …and within them, nothing moves.
        assert_eq!(scroll_to_cursor(5, 6, 10, 3), 5);
        // A text that got shorter does not leave rows empty.
        assert_eq!(scroll_to_cursor(8, 3, 4, 4), 0);
        assert_eq!(scroll_to_cursor(8, 5, 6, 3), 3);
    }
}

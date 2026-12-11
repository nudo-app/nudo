//! The popup that chooses the colour of a stage: the twelve pairs of the stage palette as
//! swatches in two rows, a `#` field for any other colour, and a preview of the stage's mark
//! with the colours that would be saved. It knows nothing of `App`: it is handed the stage's
//! name, the colour it shows on this terminal's background and whether that background is
//! light, and says which colours to save.
//!
//! A swatch saves both colours of its pair (`dark`, and `light` for a light background); the
//! field saves only the colour of the background it is on, the one `--color` or
//! `--color-light` sets, and keeps the other.

use nudo_core::color::{STAGE_PALETTE, text_color};
use nudo_core::model::Rgb;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use super::Outcome;
use super::panel::{PAD, Panel, PanelAreas};
use super::text_input::{Count, TextInput};
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;

/// Swatches in a row.
const PER_ROW: usize = 6;
/// Columns of a swatch.
const CELL: u16 = 6;
/// Columns between two swatches.
const GAP: u16 = 1;
/// Characters the field takes: `#` and six digits.
const FIELD_CHARS: usize = 7;
/// Rows of the popup's body: two of swatches, a gap, the field, its error and the preview.
const BODY_ROWS: usize = 6;

/// What it saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chosen {
    /// A swatch: the colour for a dark background and the one for a light background.
    Pair(Rgb, Rgb),
    /// The field on a dark background: the colour `--color` sets.
    Dark(Rgb),
    /// The field on a light background: the colour `--color-light` sets.
    Light(Rgb),
}

/// Where the keys go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Swatches,
    Field,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColorPicker {
    /// The stage's name, for the preview.
    name: String,
    focus: Focus,
    /// Whether the terminal's background is light, which the field writes the colour of.
    on_light: bool,
    /// The swatch chosen.
    swatch: usize,
    field: TextInput,
    /// Whether the last `enter` found that the field is not a colour.
    invalid: bool,
}

impl ColorPicker {
    /// The picker of a stage called `name` whose colour on this background (`on_light`: a
    /// light one) is `color`. When it is one of the palette's the swatch starts chosen;
    /// otherwise the field does, with the colour.
    pub fn new(name: String, color: Rgb, on_light: bool) -> Self {
        let at = STAGE_PALETTE
            .iter()
            .position(|pair| pair.dark == color || pair.light == color);
        let field = TextInput::new(&color.to_string()).limited(FIELD_CHARS, Count::All);
        Self {
            name,
            on_light,
            focus: if at.is_some() {
                Focus::Swatches
            } else {
                Focus::Field
            },
            swatch: at.unwrap_or(0),
            field,
            invalid: false,
        }
    }

    #[cfg(test)]
    pub fn focus(&self) -> Focus {
        self.focus
    }

    #[cfg(test)]
    pub fn swatch(&self) -> usize {
        self.swatch
    }

    /// The text of the field, without the `#` before it.
    #[cfg(test)]
    pub fn text(&self) -> &str {
        self.field.text()
    }

    /// Whether the last `enter` found that the field is not a colour.
    #[cfg(test)]
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// Whether `key` may save something: an `enter` on a swatch, or on a field that holds a
    /// colour.
    pub fn may_write(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter && (self.focus == Focus::Swatches || self.parsed().is_some())
    }

    fn parsed(&self) -> Option<Rgb> {
        self.field.text().trim().parse().ok()
    }

    /// Chooses the swatch `index`, as a click on it does, and leaves the field. An index
    /// that is not a swatch does nothing.
    pub fn click(&mut self, index: usize) {
        if index < STAGE_PALETTE.len() {
            self.swatch = index;
            self.focus = Focus::Swatches;
        }
    }

    /// `esc` cancels, `tab` goes between the swatches and the field, `enter` saves. On the
    /// swatches the arrows and `hjkl` move; in the field every other key is typed.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Chosen> {
        match key.code {
            KeyCode::Esc => Outcome::Cancel,
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Swatches => Focus::Field,
                    Focus::Field => Focus::Swatches,
                };
                Outcome::Consumed
            }
            KeyCode::Enter => self.save(),
            _ => match self.focus {
                Focus::Swatches => self.move_swatch(key.code),
                Focus::Field => self.type_in_field(key),
            },
        }
    }

    fn save(&mut self) -> Outcome<Chosen> {
        match self.focus {
            Focus::Swatches => {
                let pair = STAGE_PALETTE[self.swatch];
                Outcome::Submit(Chosen::Pair(pair.dark, pair.light))
            }
            Focus::Field => match self.preview() {
                Some(chosen) => Outcome::Submit(chosen),
                None => {
                    self.invalid = true;
                    Outcome::Consumed
                }
            },
        }
    }

    fn move_swatch(&mut self, code: KeyCode) -> Outcome<Chosen> {
        let last = STAGE_PALETTE.len() - 1;
        self.swatch = match code {
            KeyCode::Left | KeyCode::Char('h') => self.swatch.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => (self.swatch + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => self.swatch.saturating_sub(PER_ROW),
            KeyCode::Down | KeyCode::Char('j') => (self.swatch + PER_ROW).min(last),
            _ => self.swatch,
        };
        Outcome::Consumed
    }

    /// Edits the field, which forgets the error once its text changes.
    fn type_in_field(&mut self, key: KeyEvent) -> Outcome<Chosen> {
        let before = self.field.text().to_string();
        let handled = self.field.handle_key(key);
        if self.field.text() != before {
            self.invalid = false;
        }
        match handled {
            Outcome::Ignored => Outcome::Ignored,
            _ => Outcome::Consumed,
        }
    }

    /// What `enter` would save: the pair of the swatch, or the colour in the field, when it
    /// is one, as that of this background.
    fn preview(&self) -> Option<Chosen> {
        match self.focus {
            Focus::Swatches => {
                let pair = STAGE_PALETTE[self.swatch];
                Some(Chosen::Pair(pair.dark, pair.light))
            }
            Focus::Field => self.parsed().map(|color| {
                if self.on_light {
                    Chosen::Light(color)
                } else {
                    Chosen::Dark(color)
                }
            }),
        }
    }

    /// The area of each swatch, in the order of the palette, for a body of the popup's full
    /// width with text `room` columns wide. One the room or the screen leaves no space for is
    /// empty, so that the indexes stay those of the palette.
    pub fn cells(body: Rect, room: usize) -> Vec<Rect> {
        let text = Rect::new(body.x + PAD, body.y, to_u16(room), body.height.min(2));
        (0..STAGE_PALETTE.len())
            .map(|i| {
                let x = text.x + to_u16(i % PER_ROW) * (CELL + GAP);
                let y = text.y + to_u16(i / PER_ROW);
                Rect::new(x, y, CELL, 1).intersection(text)
            })
            .collect()
    }

    /// Draws the popup in `area`; returns it and where its swatches are.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: Theme) -> (Rect, Vec<Rect>) {
        let heading = fl!("tui-color-heading");
        let hint = match self.focus {
            Focus::Swatches => fl!("tui-color-hint-swatches"),
            Focus::Field => fl!("tui-color-hint-field"),
        };
        let panel = Panel {
            heading: &heading,
            subtitle: None,
            search: None,
            hint: &hint,
        };
        let PanelAreas {
            popup, body, room, ..
        } = panel.render(area, frame.buffer_mut(), theme, BODY_ROWS);
        let cells = Self::cells(body, room);
        for (index, cell) in cells.iter().enumerate() {
            self.draw_swatch(frame, *cell, index, theme);
        }
        let line_at = |row: u16| Rect::new(body.x + PAD, body.y + row, to_u16(room), 1);
        if body.height > 3 {
            let at = line_at(3);
            let typed = Line::from(vec![
                Span::styled("# ", theme.dim()),
                Span::styled(truncate(self.field.text(), room), theme.text()),
            ]);
            frame.render_widget(Paragraph::new(typed), at);
            if self.focus == Focus::Field {
                let before = self.field.text()[..self.field.cursor()].width();
                let x = (at.x + to_u16(2 + before)).min(at.right().saturating_sub(1));
                frame.set_cursor_position(Position::new(x, at.y));
            }
        }
        if body.height > 4 && self.invalid {
            let error = Line::styled(
                truncate(&fl!("tui-color-invalid"), room),
                Style::new().fg(theme.danger()),
            );
            frame.render_widget(Paragraph::new(error), line_at(4));
        }
        if body.height > 5 {
            frame.render_widget(Paragraph::new(self.preview_line(theme, room)), line_at(5));
        }
        (popup, cells)
    }

    /// A swatch: its colour for this background, with a `✓` on the chosen one while the
    /// keys are on the swatches and a `·` while they are in the field.
    fn draw_swatch(&self, frame: &mut Frame, cell: Rect, index: usize, theme: Theme) {
        if cell.is_empty() {
            return;
        }
        let pair = STAGE_PALETTE[index];
        let shown = if theme.is_light() {
            pair.light
        } else {
            pair.dark
        };
        let style = Style::new()
            .bg(theme.rgb_color(shown))
            .fg(theme.rgb_color(text_color(shown)));
        let mark = match (index == self.swatch, self.focus) {
            (true, Focus::Swatches) => "✓",
            (true, Focus::Field) => "·",
            (false, _) => " ",
        };
        let text = format!("{mark:^width$}", width = usize::from(CELL));
        let text = truncate(&text, usize::from(cell.width));
        frame.render_widget(Paragraph::new(Line::styled(text, style)), cell);
    }

    /// The stage's mark and name in the colour chosen, and the hex values that go with it.
    fn preview_line(&self, theme: Theme, room: usize) -> Line<'static> {
        let Some(chosen) = self.preview() else {
            return Line::styled(truncate(&self.name, room), theme.dim());
        };
        let (shown, values) = match chosen {
            Chosen::Pair(dark, light) => (
                if theme.is_light() { light } else { dark },
                fl!(
                    "tui-color-both",
                    dark = dark.to_string(),
                    light = light.to_string()
                ),
            ),
            Chosen::Dark(color) | Chosen::Light(color) => (color, format!("#{color}")),
        };
        let style = Style::new().fg(theme.rgb_color(shown));
        let name = truncate(&self.name, room.saturating_sub(values.width() + 4));
        Line::from(vec![
            Span::styled(format!("● {name}"), style),
            Span::styled(format!("  {values}"), theme.dim()),
        ])
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::KeyModifiers;

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press(picker: &mut ColorPicker, code: KeyCode) -> Outcome<Chosen> {
        picker.handle_key(key(code))
    }

    fn type_text(picker: &mut ColorPicker, text: &str) {
        for c in text.chars() {
            press(picker, KeyCode::Char(c));
        }
    }

    fn clear(picker: &mut ColorPicker) {
        for _ in 0..8 {
            press(picker, KeyCode::Backspace);
        }
    }

    fn opened() -> ColorPicker {
        ColorPicker::new("Ready".into(), STAGE_PALETTE[0].dark, false)
    }

    #[test]
    fn a_colour_of_the_palette_starts_with_its_swatch_chosen() {
        let picker = ColorPicker::new("x".into(), STAGE_PALETTE[4].dark, false);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 4));
        // The light colour of a pair is its pair too.
        let picker = ColorPicker::new("x".into(), STAGE_PALETTE[7].light, true);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 7));
    }

    #[test]
    fn a_light_background_opens_with_the_light_colour_in_the_field() {
        let picker = ColorPicker::new("x".into(), Rgb::new(9, 8, 7), true);
        assert_eq!((picker.focus(), picker.text()), (Focus::Field, "090807"));
    }

    #[test]
    fn any_other_colour_starts_in_the_field_with_it() {
        let picker = ColorPicker::new("x".into(), Rgb::new(1, 2, 3), false);
        assert_eq!(picker.focus(), Focus::Field);
        assert_eq!(picker.text(), "010203");
    }

    #[test]
    fn the_arrows_and_hjkl_move_over_the_swatches_and_stop_at_the_edges() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Left);
        press(&mut picker, KeyCode::Up);
        assert_eq!(picker.swatch(), 0);
        press(&mut picker, KeyCode::Right);
        press(&mut picker, KeyCode::Char('l'));
        assert_eq!(picker.swatch(), 2);
        press(&mut picker, KeyCode::Down);
        assert_eq!(picker.swatch(), 8);
        press(&mut picker, KeyCode::Char('j'));
        assert_eq!(picker.swatch(), 11);
        press(&mut picker, KeyCode::Right);
        assert_eq!(picker.swatch(), 11);
        press(&mut picker, KeyCode::Char('k'));
        assert_eq!(picker.swatch(), 5);
        press(&mut picker, KeyCode::Char('h'));
        assert_eq!(picker.swatch(), 4);
    }

    #[test]
    fn tab_goes_to_the_field_and_back_and_letters_are_typed_there() {
        let mut picker = opened();
        assert_eq!(press(&mut picker, KeyCode::Tab), Outcome::Consumed);
        assert_eq!(picker.focus(), Focus::Field);
        clear(&mut picker);
        type_text(&mut picker, "jkh");
        assert_eq!((picker.text(), picker.swatch()), ("jkh", 0));
        press(&mut picker, KeyCode::BackTab);
        assert_eq!(picker.focus(), Focus::Swatches);
        // On the swatches a letter is a move, not text.
        press(&mut picker, KeyCode::Char('l'));
        assert_eq!((picker.text(), picker.swatch()), ("jkh", 1));
    }

    #[test]
    fn enter_on_a_swatch_saves_both_colours_of_its_pair() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Right);
        let pair = STAGE_PALETTE[1];
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Pair(pair.dark, pair.light))
        );
    }

    #[test]
    fn enter_in_the_field_saves_a_single_colour_with_or_without_the_hash() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Tab);
        clear(&mut picker);
        type_text(&mut picker, "#FFaa00");
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Dark(Rgb::new(0xff, 0xaa, 0)))
        );
        clear(&mut picker);
        type_text(&mut picker, "00ff00");
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Dark(Rgb::new(0, 0xff, 0)))
        );
    }

    #[test]
    fn the_field_takes_seven_characters_at_most() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Tab);
        clear(&mut picker);
        type_text(&mut picker, "#1234567890");
        assert_eq!(picker.text().chars().count(), FIELD_CHARS);
    }

    #[test]
    fn an_invalid_hex_stays_open_with_the_error_until_it_is_edited() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Tab);
        clear(&mut picker);
        type_text(&mut picker, "12zz");
        assert!(!picker.may_write(key(KeyCode::Enter)));
        assert_eq!(press(&mut picker, KeyCode::Enter), Outcome::Consumed);
        assert!(picker.is_invalid());
        type_text(&mut picker, "x");
        assert!(!picker.is_invalid());
        clear(&mut picker);
        type_text(&mut picker, "123456");
        assert!(picker.may_write(key(KeyCode::Enter)));
        assert!(!picker.may_write(key(KeyCode::Char('a'))));
    }

    #[test]
    fn esc_cancels_from_either_place() {
        let mut picker = opened();
        assert_eq!(press(&mut picker, KeyCode::Esc), Outcome::Cancel);
        press(&mut picker, KeyCode::Tab);
        assert_eq!(press(&mut picker, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn a_click_chooses_a_swatch_and_leaves_the_field() {
        let mut picker = ColorPicker::new("x".into(), Rgb::new(1, 2, 3), false);
        picker.click(9);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 9));
        picker.click(40);
        assert_eq!(picker.swatch(), 9);
    }

    #[test]
    fn the_swatches_are_two_rows_of_six_and_a_narrow_room_cuts_the_last_ones() {
        let body = Rect::new(10, 5, 60, 6);
        let cells = ColorPicker::cells(body, 56);
        assert_eq!(cells.len(), 12);
        assert_eq!(cells[0], Rect::new(12, 5, 6, 1));
        assert_eq!(cells[5], Rect::new(47, 5, 6, 1));
        assert_eq!(cells[6], Rect::new(12, 6, 6, 1));
        let cut = ColorPicker::cells(body, 20);
        assert_eq!(cut[2], Rect::new(26, 5, 6, 1));
        assert!(cut[3].is_empty() && cut[11].is_empty());
        // A body with no room for the second row leaves its swatches out.
        let short = ColorPicker::cells(Rect::new(10, 5, 60, 1), 56);
        assert!(short[6].is_empty() && !short[5].is_empty());
    }

    #[test]
    fn a_narrow_popup_wraps_its_keys_below_the_preview() {
        let draw = |width: u16| {
            let area = Rect::new(0, 0, width, 30);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, 30)).unwrap();
            let mut popup = Rect::default();
            terminal
                .draw(|frame| {
                    popup = opened().render(frame, area, Theme::default()).0;
                })
                .unwrap();
            (popup, terminal.backend().buffer().clone())
        };
        let (wide, _) = draw(80);
        let (narrow, buf) = draw(40);
        assert!(narrow.height > wide.height);
        let row = |y: u16| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        };
        // Body rows start after the chrome above; the preview is the body's sixth row.
        let foot: String = (narrow.bottom() - 4..narrow.bottom() - 1)
            .map(row)
            .collect();
        assert!(foot.contains("esc"), "{foot}");
        let preview_y = narrow.bottom() - 2 - (narrow.height - wide.height + 1) - 1;
        assert!(!row(preview_y).contains("esc"), "{}", row(preview_y));
    }
}

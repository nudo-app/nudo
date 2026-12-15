//! The popup that chooses the colour of a stage or of a label. For a stage: 36 swatches in a
//! 6×6 grid, the 18 tones of the theme (the six normal ANSI tones, the six mixed ones between
//! them and the six bright ones), painted with the theme (ADR 0137, 0146), then 18 fixed
//! pairs of colours for a dark and a light background (ADR 0166), a `#` field for any other
//! colour, and a preview of the stage's mark with what would be saved. It knows nothing of
//! `App`: it is handed the stage's name, its colour on this terminal's background, its tone
//! and whether that background is light, and says what to save.
//!
//! A tone swatch saves a tone, which the stage then paints with whatever the theme makes of
//! it; a pair saves both colours and no tone, so the stage keeps them whatever the theme;
//! the field saves only the colour of the background it is on, the one `--color` or
//! `--color-light` sets, and keeps the other, and the stage stops following a tone. Roles
//! of the theme are not swatches: a stage that has one opens with the swatch of its ANSI
//! equivalent as the closest, chosen only once the user moves or clicks.
//!
//! For a label there are 36 swatches in a 6×6 grid, in fixed positions: the 12 tones of the
//! theme, the 12 of `PALETTE` and the 12 of `EXTRA_LABEL_COLORS`. Every one saves a plain
//! hex, a tone's being the one the theme gives it on this background: the label does not
//! follow the theme afterwards.

use nudo_core::color::{
    EXTRA_LABEL_COLORS, EXTRA_STAGE_COLORS, PALETTE, StageColors, TONE_COLORS, role_fallback,
};
use nudo_core::model::{Rgb, StageTone};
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
/// Rows of the popup's body besides those of swatches: a gap, the field, its error and the
/// preview.
const OTHER_ROWS: usize = 4;

/// What the popup chooses the colour of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Stage,
    Label,
}

/// A swatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swatch {
    /// A tone, painted with what the theme makes of it.
    Tone(StageTone),
    /// A pair of colours that follows no theme: one for each background.
    Pair(StageColors),
    /// A colour of its own.
    Fixed(Rgb),
}

/// What it saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chosen {
    /// A swatch: the tone the stage is painted with.
    Tone(StageTone),
    /// A pair swatch: both colours of the stage, and no tone.
    Pair(StageColors),
    /// The field on a dark background: the colour `--color` sets.
    Dark(Rgb),
    /// The field on a light background: the colour `--color-light` sets.
    Light(Rgb),
    /// A swatch or the field of a label: its colour.
    Fixed(Rgb),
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
    mode: Mode,
    /// The swatches, in the order of the grid.
    swatches: Vec<Swatch>,
    focus: Focus,
    /// Whether the terminal's background is light, which the field writes the colour of.
    on_light: bool,
    /// The swatch the cursor is on.
    swatch: usize,
    /// The role the stage has, when the swatch is only its closest ANSI tone: until the
    /// user moves or clicks, `enter` keeps the role.
    role: Option<StageTone>,
    field: TextInput,
    /// Whether the last `enter` found that the field is not a colour.
    invalid: bool,
}

impl ColorPicker {
    /// The picker of a stage called `name` whose colour on this background (`on_light`: a
    /// light one) is `color` and whose tone is `tone`. A tone, or the ANSI equivalent of a
    /// role, starts with its swatch; with no tone, a colour of a pair of the picker does, and
    /// any other starts in the field, with the colour.
    pub fn new(name: String, color: Rgb, tone: Option<StageTone>, on_light: bool) -> Self {
        let ansi = |tone: StageTone| {
            StageTone::PICKABLE
                .iter()
                .position(|t| *t == role_fallback(tone))
        };
        let at = tone.and_then(ansi).or_else(|| {
            TONE_COLORS
                .iter()
                .chain(&EXTRA_STAGE_COLORS)
                .position(|pair| pair.dark == color || pair.light == color)
        });
        let field = TextInput::new(&color.to_string()).limited(FIELD_CHARS, Count::All);
        Self {
            name,
            mode: Mode::Stage,
            swatches: StageTone::PICKABLE
                .map(Swatch::Tone)
                .into_iter()
                .chain(EXTRA_STAGE_COLORS.map(Swatch::Pair))
                .collect(),
            on_light,
            focus: if at.is_some() {
                Focus::Swatches
            } else {
                Focus::Field
            },
            swatch: at.unwrap_or(0),
            role: tone.filter(|tone| tone.is_role()),
            field,
            invalid: false,
        }
    }

    /// The picker of a label called `name` whose colour is `color`, if it has one. The
    /// swatch of that colour starts chosen; with none, the field does, with the colour.
    pub fn for_label(name: String, color: Option<Rgb>, theme: Theme) -> Self {
        let swatches: Vec<Swatch> = StageTone::ANSI
            .iter()
            .map(|tone| theme.tone_rgb(*tone))
            .chain(PALETTE)
            .chain(EXTRA_LABEL_COLORS)
            .map(Swatch::Fixed)
            .collect();
        let at = color.and_then(|color| swatches.iter().position(|s| *s == Swatch::Fixed(color)));
        let text = color.map(|color| color.to_string()).unwrap_or_default();
        Self {
            name,
            mode: Mode::Label,
            swatches,
            on_light: theme.is_light(),
            focus: if at.is_some() {
                Focus::Swatches
            } else {
                Focus::Field
            },
            swatch: at.unwrap_or(0),
            role: None,
            field: TextInput::new(&text).limited(FIELD_CHARS, Count::All),
            invalid: false,
        }
    }

    /// The rows of swatches.
    fn swatch_rows(&self) -> usize {
        self.swatches.len().div_ceil(PER_ROW)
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
        if index < self.swatches.len() {
            self.swatch = index;
            self.role = None;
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
            Focus::Swatches => Outcome::Submit(self.swatch_chosen()),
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
        let last = self.swatches.len() - 1;
        let before = self.swatch;
        self.swatch = match code {
            KeyCode::Left | KeyCode::Char('h') => self.swatch.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => (self.swatch + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => self.swatch.saturating_sub(PER_ROW),
            KeyCode::Down | KeyCode::Char('j') => (self.swatch + PER_ROW).min(last),
            _ => self.swatch,
        };
        if self.swatch != before {
            self.role = None;
        }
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

    /// What `enter` on the swatches saves: the role the stage has while the cursor is still
    /// on its closest swatch, else the swatch's tone or colour.
    fn swatch_chosen(&self) -> Chosen {
        match self.swatches[self.swatch] {
            Swatch::Tone(tone) => Chosen::Tone(self.role.unwrap_or(tone)),
            Swatch::Pair(pair) => Chosen::Pair(pair),
            Swatch::Fixed(color) => Chosen::Fixed(color),
        }
    }

    /// What `enter` would save: the tone of the swatch, or the colour in the field, when it
    /// is one, as that of this background.
    fn preview(&self) -> Option<Chosen> {
        match self.focus {
            Focus::Swatches => Some(self.swatch_chosen()),
            Focus::Field => self.parsed().map(|color| {
                if self.mode == Mode::Label {
                    Chosen::Fixed(color)
                } else if self.on_light {
                    Chosen::Light(color)
                } else {
                    Chosen::Dark(color)
                }
            }),
        }
    }

    /// The area of each of `count` swatches, in the order of the grid, for a body of the
    /// popup's full width with text `room` columns wide. One the room or the screen leaves no
    /// space for is empty, so that the indexes stay those of the grid.
    pub fn cells(body: Rect, room: usize, count: usize) -> Vec<Rect> {
        let rows = to_u16(count.div_ceil(PER_ROW));
        let text = Rect::new(body.x + PAD, body.y, to_u16(room), body.height.min(rows));
        (0..count)
            .map(|i| {
                let x = text.x + to_u16(i % PER_ROW) * (CELL + GAP);
                let y = text.y + to_u16(i / PER_ROW);
                Rect::new(x, y, CELL, 1).intersection(text)
            })
            .collect()
    }

    /// Draws the popup in `area`; returns it and where its swatches are.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: Theme) -> (Rect, Vec<Rect>) {
        let rows = self.swatch_rows();
        let heading = match self.mode {
            Mode::Stage => fl!("tui-color-heading"),
            Mode::Label => fl!("tui-color-heading-label"),
        };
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
        } = panel.render(area, frame.buffer_mut(), theme, rows + OTHER_ROWS);
        let cells = Self::cells(body, room, self.swatches.len());
        for (index, cell) in cells.iter().enumerate() {
            self.draw_swatch(frame, *cell, index, theme);
        }
        let line_at = |row: u16| Rect::new(body.x + PAD, body.y + row, to_u16(room), 1);
        let field_row = to_u16(rows + 1);
        if body.height > field_row {
            let at = line_at(field_row);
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
        if body.height > field_row + 1 && self.invalid {
            let error = Line::styled(
                truncate(&fl!("tui-color-invalid"), room),
                Style::new().fg(theme.danger()),
            );
            frame.render_widget(Paragraph::new(error), line_at(field_row + 1));
        }
        if body.height > field_row + 2 {
            let line = self.preview_line(theme, room);
            frame.render_widget(Paragraph::new(line), line_at(field_row + 2));
        }
        (popup, cells)
    }

    /// A swatch: the colour the theme gives its tone, with a `✓` on the chosen one while the
    /// keys are on the swatches and a `·` while they are in the field. The closest one to a
    /// role is marked `≈` instead of `✓` until something else is chosen.
    fn draw_swatch(&self, frame: &mut Frame, cell: Rect, index: usize, theme: Theme) {
        if cell.is_empty() {
            return;
        }
        let (bg, fg) = match self.swatches[index] {
            Swatch::Tone(tone) => {
                let bg = theme.tone_color(tone);
                (bg, theme.pill_text(bg))
            }
            Swatch::Pair(pair) => {
                let bg = theme.rgb_color(if self.on_light { pair.light } else { pair.dark });
                (bg, theme.pill_text(bg))
            }
            Swatch::Fixed(color) => theme.label_pill(color),
        };
        let style = Style::new().bg(bg).fg(fg);
        let mark = match (index == self.swatch, self.focus) {
            (true, Focus::Swatches) if self.role.is_some() => "≈",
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
            Chosen::Tone(tone) => (theme.tone_color(tone), tone.to_string()),
            Chosen::Pair(pair) => (
                theme.rgb_color(if self.on_light { pair.light } else { pair.dark }),
                format!("#{} #{}", pair.dark, pair.light),
            ),
            Chosen::Dark(color) | Chosen::Light(color) | Chosen::Fixed(color) => {
                (theme.rgb_color(color), format!("#{color}"))
            }
        };
        let style = Style::new().fg(shown);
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
        ColorPicker::new("Ready".into(), TONE_COLORS[0].dark, None, false)
    }

    #[test]
    fn a_colour_of_the_palette_starts_with_its_swatch_chosen() {
        let picker = ColorPicker::new("x".into(), TONE_COLORS[4].dark, None, false);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 4));
        // The light colour of a pair is its pair too.
        let picker = ColorPicker::new("x".into(), TONE_COLORS[7].light, None, true);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 7));
    }

    #[test]
    fn a_light_background_opens_with_the_light_colour_in_the_field() {
        let picker = ColorPicker::new("x".into(), Rgb::new(9, 8, 7), None, true);
        assert_eq!((picker.focus(), picker.text()), (Focus::Field, "090807"));
    }

    #[test]
    fn any_other_colour_starts_in_the_field_with_it() {
        let picker = ColorPicker::new("x".into(), Rgb::new(1, 2, 3), None, false);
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
        assert_eq!(picker.swatch(), 14);
        press(&mut picker, KeyCode::Char('j'));
        assert_eq!(picker.swatch(), 20);
        press(&mut picker, KeyCode::Char('j'));
        press(&mut picker, KeyCode::Char('j'));
        press(&mut picker, KeyCode::Char('j'));
        assert_eq!(picker.swatch(), 35);
        press(&mut picker, KeyCode::Right);
        assert_eq!(picker.swatch(), 35);
        press(&mut picker, KeyCode::Char('k'));
        assert_eq!(picker.swatch(), 29);
        press(&mut picker, KeyCode::Char('h'));
        assert_eq!(picker.swatch(), 28);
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
    fn a_swatch_saves_a_tone() {
        let mut picker = opened();
        press(&mut picker, KeyCode::Right);
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Tone(StageTone::Green))
        );
        picker.click(9);
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Tone(StageTone::Azure))
        );
        picker.click(17);
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Tone(StageTone::BrightCyan))
        );
        // There is no 37th swatch: a click on it does nothing.
        picker.click(36);
        assert_eq!(picker.swatch(), 17);
    }

    #[test]
    fn the_stage_grid_is_the_18_tones_then_the_18_pairs() {
        let picker = opened();
        assert_eq!((picker.swatches.len(), picker.swatch_rows()), (36, 6));
        assert_eq!(picker.swatches[17], Swatch::Tone(StageTone::BrightCyan));
        assert_eq!(picker.swatches[18], Swatch::Pair(EXTRA_STAGE_COLORS[0]));
        assert_eq!(picker.swatches[35], Swatch::Pair(EXTRA_STAGE_COLORS[17]));
        let mut picker = opened();
        picker.click(17);
        press(&mut picker, KeyCode::Char('j'));
        assert_eq!(picker.swatch(), 23);
    }

    #[test]
    fn a_pair_swatch_saves_both_colours() {
        let mut picker = opened();
        for (index, pair) in [(18, EXTRA_STAGE_COLORS[0]), (35, EXTRA_STAGE_COLORS[17])] {
            picker.click(index);
            assert_eq!(
                press(&mut picker, KeyCode::Enter),
                Outcome::Submit(Chosen::Pair(pair))
            );
        }
    }

    #[test]
    fn a_stage_with_the_colour_of_a_pair_opens_on_its_swatch() {
        let pair = EXTRA_STAGE_COLORS[5];
        let picker = ColorPicker::new("x".into(), pair.dark, None, false);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 23));
        let picker = ColorPicker::new("x".into(), pair.light, None, true);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 23));
    }

    #[test]
    fn a_pair_swatch_is_painted_with_the_colour_of_the_background() {
        let pair = EXTRA_STAGE_COLORS[0];
        for (on_light, shown) in [(false, pair.dark), (true, pair.light)] {
            let mut picker = ColorPicker::new("x".into(), pair.dark, None, on_light);
            picker.click(18);
            let theme = Theme::new(on_light, true);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 30)).unwrap();
            let mut cells = Vec::new();
            terminal
                .draw(|frame| {
                    cells = picker.render(frame, Rect::new(0, 0, 80, 30), theme).1;
                })
                .unwrap();
            let [r, g, b] = shown.channels();
            let cell = &terminal.backend().buffer()[(cells[18].x, cells[18].y)];
            assert_eq!(cell.bg, ratatui::style::Color::Rgb(r, g, b));
        }
    }

    #[test]
    fn a_role_stage_opens_near_its_tone() {
        for (role, ansi, at) in [
            (StageTone::Accent, StageTone::Cyan, 5),
            (StageTone::Danger, StageTone::Red, 0),
            (StageTone::Warning, StageTone::Yellow, 2),
            (StageTone::Success, StageTone::Green, 1),
        ] {
            let mut picker = ColorPicker::new("x".into(), Rgb::new(1, 2, 3), Some(role), false);
            assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, at));
            // Nothing is chosen: an enter keeps the role.
            assert_eq!(
                press(&mut picker, KeyCode::Enter),
                Outcome::Submit(Chosen::Tone(role))
            );
            // Choosing the closest one, by moving off it and back, saves the ANSI tone.
            press(&mut picker, KeyCode::Right);
            press(&mut picker, KeyCode::Left);
            assert_eq!(
                press(&mut picker, KeyCode::Enter),
                Outcome::Submit(Chosen::Tone(ansi)),
                "{role}"
            );
        }
    }

    #[test]
    fn an_ansi_tone_opens_on_its_swatch() {
        let picker = ColorPicker::new(
            "x".into(),
            Rgb::new(1, 2, 3),
            Some(StageTone::BrightMagenta),
            false,
        );
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 16));
        let picker = ColorPicker::new(
            "x".into(),
            Rgb::new(1, 2, 3),
            Some(StageTone::Orange),
            false,
        );
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 6));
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
        let mut picker = ColorPicker::new("x".into(), Rgb::new(1, 2, 3), None, false);
        picker.click(9);
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 9));
        picker.click(40);
        assert_eq!(picker.swatch(), 9);
    }

    #[test]
    fn the_swatches_are_two_rows_of_six_and_a_narrow_room_cuts_the_last_ones() {
        let body = Rect::new(10, 5, 60, 6);
        let cells = ColorPicker::cells(body, 56, 12);
        assert_eq!(cells.len(), 12);
        assert_eq!(cells[0], Rect::new(12, 5, 6, 1));
        assert_eq!(cells[5], Rect::new(47, 5, 6, 1));
        assert_eq!(cells[6], Rect::new(12, 6, 6, 1));
        let cut = ColorPicker::cells(body, 20, 12);
        assert_eq!(cut[2], Rect::new(26, 5, 6, 1));
        assert!(cut[3].is_empty() && cut[11].is_empty());
        // A body with no room for the second row leaves its swatches out.
        let short = ColorPicker::cells(Rect::new(10, 5, 60, 1), 56, 12);
        assert!(short[6].is_empty() && !short[5].is_empty());
    }

    fn label_picker(color: Option<Rgb>) -> ColorPicker {
        ColorPicker::for_label("bug".into(), color, Theme::new(false, true))
    }

    #[test]
    fn a_label_has_36_swatches_in_a_6_by_6_grid() {
        let picker = label_picker(None);
        assert_eq!(picker.swatches.len(), 36);
        assert_eq!(picker.swatch_rows(), 6);
        let cells = ColorPicker::cells(Rect::new(0, 0, 60, 10), 56, 36);
        assert_eq!(cells.len(), 36);
        assert_eq!(cells[35], Rect::new(2 + 5 * 7, 5, 6, 1));
        // The theme's tones, then PALETTE, then the extras, in fixed positions.
        assert_eq!(picker.swatches[12], Swatch::Fixed(PALETTE[0]));
        assert_eq!(picker.swatches[24], Swatch::Fixed(EXTRA_LABEL_COLORS[0]));
        let mut picker = label_picker(None);
        picker.click(35);
        press(&mut picker, KeyCode::Down);
        assert_eq!(picker.swatch(), 35);
        press(&mut picker, KeyCode::Up);
        assert_eq!(picker.swatch(), 29);
    }

    #[test]
    fn a_label_opens_on_the_swatch_of_its_colour_or_on_the_field() {
        let picker = label_picker(Some(PALETTE[3]));
        assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, 15));
        let picker = label_picker(Some(Rgb::new(1, 2, 3)));
        assert_eq!((picker.focus(), picker.text()), (Focus::Field, "010203"));
        let picker = label_picker(None);
        assert_eq!((picker.focus(), picker.text()), (Focus::Field, ""));
    }

    #[test]
    fn enter_on_a_tone_stores_its_hex_and_the_field_a_fixed_colour() {
        let theme = Theme::new(false, true);
        let mut picker = label_picker(Some(PALETTE[0]));
        picker.click(1);
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Fixed(theme.tone_rgb(StageTone::Green)))
        );
        press(&mut picker, KeyCode::Tab);
        clear(&mut picker);
        type_text(&mut picker, "#0052CC");
        assert_eq!(
            press(&mut picker, KeyCode::Enter),
            Outcome::Submit(Chosen::Fixed(Rgb::new(0, 0x52, 0xcc)))
        );
    }

    #[test]
    fn the_label_popup_draws_all_its_swatches() {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 30)).unwrap();
        let mut cells = Vec::new();
        terminal
            .draw(|frame| {
                let picker = label_picker(Some(PALETTE[1]));
                cells = picker
                    .render(frame, Rect::new(0, 0, 80, 30), Theme::new(false, true))
                    .1;
            })
            .unwrap();
        assert_eq!(cells.len(), 36);
        assert!(cells.iter().all(|cell| !cell.is_empty()));
        assert_eq!(
            terminal.backend().buffer()[(cells[13].x + 2, cells[13].y)].symbol(),
            "✓"
        );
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

//! The row of date buttons below the new-task input: `tab` reaches it, the arrows walk it,
//! `space` or a click writes the date at the end of the text.

use ratatui::layout::Rect;

use super::*;
use crate::tui::app::Chip;

const SIZE: (u16, u16) = (100, 30);

/// The new-task input open and drawn, so that its buttons are on the frame map.
fn adding(text: &str) -> Fixture {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, text);
    render(&mut f.app, SIZE.0, SIZE.1);
    f
}

fn text(f: &Fixture) -> String {
    match f.app.modal() {
        Modal::Input(input) => input.field.text().to_string(),
        other => panic!("unexpected {other:?}"),
    }
}

fn focus(f: &Fixture) -> Option<Chip> {
    match f.app.modal() {
        Modal::Input(input) => input.chip_focus().cloned(),
        other => panic!("unexpected {other:?}"),
    }
}

/// The key `code`, then a new frame, as the event loop does.
fn press(f: &mut Fixture, code: KeyCode) -> Option<Effect> {
    let effect = f.app.handle_key(key(code));
    render(&mut f.app, SIZE.0, SIZE.1);
    effect
}

fn due_of(effect: Option<Effect>) -> (String, Option<chrono::NaiveDate>) {
    match effect {
        Some(Effect::Add { title, due, .. }) => (title, due),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_row_is_below_the_draft_with_the_words_it_writes() {
    let mut f = adding("buy milk");
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    let rows: Vec<&str> = screen.lines().collect();
    let draft = rows.iter().position(|l| l.contains("buy milk")).unwrap();
    for word in ["@today", "@tomorrow", "@+2d", "@monday"] {
        assert!(rows[draft + 1].contains(word), "{word} in:\n{screen}");
    }
    let chips = &f.app.frame_map().add_chips;
    assert_eq!(
        chips
            .iter()
            .map(|(_, chip)| chip.clone())
            .collect::<Vec<_>>(),
        Chip::dates()
    );
    // The explanation offers the row.
    assert!(screen.contains("tab dates"), "{screen}");
}

#[test]
fn tab_goes_to_the_row_and_space_writes_the_date_there() {
    let mut f = adding("buy milk");
    press(&mut f, KeyCode::Tab);
    assert_eq!(focus(&f), Some(Chip::Today));
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(text(&f), "buy milk @today");
    assert_eq!(focus(&f), Some(Chip::Today));

    // Another button replaces the date, never adds a second one.
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(text(&f), "buy milk @tomorrow");
    press(&mut f, KeyCode::End);
    assert_eq!(focus(&f), Some(Chip::Monday));
    // No wrapping at the end.
    press(&mut f, KeyCode::Right);
    assert_eq!(focus(&f), Some(Chip::Monday));
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(text(&f), "buy milk @monday");
    press(&mut f, KeyCode::Home);
    assert_eq!(focus(&f), Some(Chip::Today));
    press(&mut f, KeyCode::Left);
    assert_eq!(focus(&f), Some(Chip::Today));
}

#[test]
fn enter_in_the_row_adds_the_task_with_the_date() {
    let mut f = adding("buy milk");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(
        due_of(press(&mut f, KeyCode::Enter)),
        ("buy milk".into(), Some(day(TODAY)))
    );

    let mut f = adding("call");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::End);
    press(&mut f, KeyCode::Char(' '));
    // TODAY is a Monday: the next one is a week ahead, never today.
    assert_eq!(
        due_of(press(&mut f, KeyCode::Enter)),
        ("call".into(), Some(day("2026-10-26")))
    );

    let mut f = adding("later");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(text(&f), "later @+2d");
    assert_eq!(
        due_of(press(&mut f, KeyCode::Enter)),
        ("later".into(), Some(day("2026-10-21")))
    );
}

#[test]
fn an_empty_title_with_only_a_date_adds_nothing() {
    let mut f = adding("");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(text(&f), "@today");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn esc_goes_back_to_the_text_without_closing_it() {
    let mut f = adding("x");
    press(&mut f, KeyCode::Tab);
    assert_eq!(focus(&f), Some(Chip::Today));
    press(&mut f, KeyCode::Esc);
    assert_eq!(focus(&f), None);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

#[test]
fn tab_walks_every_button_and_closes_the_ring_at_the_text() {
    let mut f = adding("x");
    let chips = Chip::dates();
    for chip in &chips {
        press(&mut f, KeyCode::Tab);
        assert_eq!(focus(&f).as_ref(), Some(chip));
    }
    press(&mut f, KeyCode::Tab);
    assert_eq!(focus(&f), None);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

#[test]
fn shift_tab_goes_from_the_text_to_the_last_button_and_back_to_the_text_from_the_first() {
    let mut f = adding("x");
    let chips = Chip::dates();
    press(&mut f, KeyCode::BackTab);
    assert_eq!(focus(&f).as_ref(), chips.last());
    for chip in chips.iter().rev().skip(1) {
        press(&mut f, KeyCode::BackTab);
        assert_eq!(focus(&f).as_ref(), Some(chip));
    }
    press(&mut f, KeyCode::BackTab);
    assert_eq!(focus(&f), None);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

#[test]
fn esc_closes_the_input_from_the_text() {
    // From the text, esc closes as it always did.
    let mut f = adding("x");
    press(&mut f, KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_click_on_the_text_goes_back_to_it_from_a_button() {
    let mut f = adding("buy milk");
    press(&mut f, KeyCode::Tab);
    assert_eq!(focus(&f), Some(Chip::Today));
    let area = f.app.frame_map().input_area.unwrap();
    click(&mut f.app, (area.x + 3, area.y));
    assert_eq!(focus(&f), None);
    assert_eq!(text(&f), "buy milk");
}

#[test]
fn a_character_goes_back_to_the_text_and_is_typed_there() {
    let mut f = adding("ab");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Char('c'));
    assert_eq!(focus(&f), None);
    assert_eq!(text(&f), "abc");
}

#[test]
fn control_combinations_are_ignored_in_the_row() {
    let mut f = adding("ab");
    press(&mut f, KeyCode::Tab);
    f.app.handle_key(ctrl('u'));
    f.app.handle_key(alt('b'));
    f.app.handle_key(key(KeyCode::Backspace));
    assert_eq!(focus(&f), Some(Chip::Today));
    assert_eq!(text(&f), "ab");
}

#[test]
fn up_from_the_first_row_goes_back_to_the_text() {
    let mut f = adding("ab");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Down);
    assert_eq!(focus(&f), Some(Chip::Today));
    press(&mut f, KeyCode::Up);
    assert_eq!(focus(&f), None);
}

#[test]
fn up_and_down_move_between_rows_when_the_row_wraps() {
    // Narrow enough for the buttons to take more than one row.
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    render(&mut f.app, 24, 30);
    let chips = f.app.frame_map().add_chips.clone();
    assert_eq!(chips.len(), 4);
    let rows: std::collections::BTreeSet<u16> = chips.iter().map(|(r, _)| r.y).collect();
    assert!(rows.len() > 1, "{chips:?}");
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(focus(&f), Some(Chip::Today));
    f.app.handle_key(key(KeyCode::Down));
    let below = focus(&f).unwrap();
    assert_ne!(below, Chip::Today);
    assert!(chips.iter().any(|(r, c)| *c == below && r.y > chips[0].0.y));
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(focus(&f), Some(Chip::Today));
}

#[test]
fn there_is_no_row_without_room_and_tab_does_nothing() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    // A list of one row has the text only.
    let screen = render(&mut f.app, 100, 6);
    assert!(f.app.frame_map().add_chips.is_empty(), "{screen}");
    assert!(!screen.contains("@today"), "{screen}");
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(focus(&f), None);
}

#[test]
fn a_button_that_is_no_longer_drawn_loses_the_focus() {
    let mut f = adding("ab");
    press(&mut f, KeyCode::Tab);
    // The terminal shrinks: no row.
    render(&mut f.app, 60, 4);
    assert_eq!(f.app.frame_map().add_chips.len(), 0);
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(focus(&f), None);
    assert_eq!(text(&f), "abc");
}

#[test]
fn a_subtask_input_has_the_row_too() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "sub");
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("@tomorrow"), "{screen}");
    assert!(
        screen.contains("enter adds, tab dates, esc cancels"),
        "{screen}"
    );
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(
        due_of(press(&mut f, KeyCode::Enter)),
        ("sub".into(), Some(day("2026-10-20")))
    );
}

#[test]
fn the_explanation_in_the_row_says_what_its_keys_do() {
    let mut f = adding("x");
    f.app.handle_key(key(KeyCode::Tab));
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(
        screen.contains("space applies, enter adds, esc text"),
        "{screen}"
    );
}

#[test]
fn the_view_that_dates_new_tasks_today_yields_to_the_button() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "x");
    render(&mut f.app, SIZE.0, SIZE.1);
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::End);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(
        due_of(press(&mut f, KeyCode::Enter)),
        ("x".into(), Some(day("2026-10-26")))
    );
}

#[test]
fn a_paste_with_the_focus_in_the_row_goes_to_the_text_and_takes_the_focus_back() {
    let mut f = adding("buy");
    press(&mut f, KeyCode::Tab);
    assert_eq!(focus(&f), Some(Chip::Today));
    f.app.handle_paste(" milk");
    assert_eq!(text(&f), "buy milk");
    assert_eq!(focus(&f), None);
}

fn center(area: Rect) -> (u16, u16) {
    (area.x + area.width / 2, area.y)
}

#[test]
fn clicking_a_button_writes_its_date_and_leaves_the_focus() {
    let mut f = adding("buy milk");
    let (area, _) = f.app.frame_map().add_chips[1].clone();
    assert_eq!(click(&mut f.app, center(area)), None);
    assert_eq!(text(&f), "buy milk @tomorrow");
    assert_eq!(focus(&f), None);

    // With the focus in the row, a click does not move it.
    render(&mut f.app, SIZE.0, SIZE.1);
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Right);
    let (area, _) = f.app.frame_map().add_chips[3].clone();
    click(&mut f.app, center(area));
    assert_eq!(text(&f), "buy milk @monday");
    assert_eq!(focus(&f), Some(Chip::Plus2d));
}

#[test]
fn other_clicks_and_the_wheel_do_nothing_while_the_input_is_open() {
    let mut f = adding("buy milk");
    let selected = f.app.selected_task().map(|t| t.id);
    let s = render(&mut f.app, SIZE.0, SIZE.1);
    // On a row of the list, on the text and on the empty space of the footer.
    for at in [spot(&s, "late one"), spot(&s, "buy milk"), (0, SIZE.1 - 1)] {
        click(&mut f.app, at);
    }
    for kind in [MouseEventKind::ScrollDown, MouseEventKind::ScrollUp] {
        f.app
            .handle_mouse(mouse(kind, spot(&s, "late one")), Instant::now());
    }
    assert_eq!(text(&f), "buy milk");
    assert_eq!(f.app.selected_task().map(|t| t.id), selected);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert_eq!(f.app.open_task(), None);
}

#[test]
fn the_row_is_drawn_at_every_height_that_has_room() {
    for height in [10, 16, 30] {
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('a')));
        render(&mut f.app, 100, height);
        assert_eq!(f.app.frame_map().add_chips.len(), 4, "height {height}");
    }
}

#[test]
fn the_english_words_are_read_as_the_days_they_name() {
    super::language::date_buttons_parse();
}

/// The style of the cell where the button `chip` starts, one in from its edge.
fn style_of(f: &mut Fixture, chip: &Chip) -> ratatui::style::Style {
    let (rect, _) = (f.app.frame_map().add_chips.iter())
        .find(|(_, c)| c == chip)
        .cloned()
        .expect("drawn");
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(SIZE.0, SIZE.1)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer().clone();
    let cell = &buf[(rect.x + 1, rect.y)];
    ratatui::style::Style::new()
        .fg(cell.fg)
        .bg(cell.bg)
        .add_modifier(cell.modifier)
}

#[test]
fn the_focused_button_blinks_between_the_selection_and_its_own_look() {
    use crate::tui::shared::anim::BlinkPhase;
    use ratatui::style::Modifier;
    let mut f = adding("x");
    let plain = style_of(&mut f, &Chip::Today);
    press(&mut f, KeyCode::Tab);
    f.app.set_blink_phase(BlinkPhase::On);
    let on = style_of(&mut f, &Chip::Today);
    f.app.set_blink_phase(BlinkPhase::Off);
    let off = style_of(&mut f, &Chip::Today);
    assert_ne!(on, off);
    assert_ne!(on, plain);
    assert_ne!(off, plain);
    assert!(off.add_modifier.contains(Modifier::UNDERLINED));
    assert!(!plain.add_modifier.contains(Modifier::UNDERLINED));
    assert!(!on.add_modifier.contains(Modifier::SLOW_BLINK));
    // The button keeps its own background while it is in its own look.
    assert_eq!(off.bg, plain.bg);
}

#[test]
fn the_loop_wakes_for_the_blink_only_while_a_button_has_the_focus() {
    let mut f = adding("x");
    let now = std::time::Instant::now();
    assert!(f.app.blink_wait(now).is_none());
    press(&mut f, KeyCode::Tab);
    assert!(f.app.blink_wait(now).is_some());
    // A new phase asks for a frame, and none is asked for once the text has the focus.
    let later = now + crate::tui::shared::anim::BLINK_HALF;
    assert!(f.app.blink_tick(later));
    press(&mut f, KeyCode::Esc);
    assert!(f.app.blink_wait(now).is_none());
    assert!(
        !f.app
            .blink_tick(later + crate::tui::shared::anim::BLINK_HALF)
    );
}

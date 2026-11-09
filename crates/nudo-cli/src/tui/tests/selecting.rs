//! Selecting text in the detail with the mouse.

use ratatui::style::Modifier;

use super::*;

/// Room for the detail beside the list, and for its notes below the fields.
const W: u16 = 120;
const H: u16 = 30;

/// Opens `due today` with `notes`, beside the list.
fn open_with_notes(f: &mut Fixture, notes: &str) {
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
}

fn press(app: &mut App, kind: MouseEventKind, at: (u16, u16)) {
    app.handle_mouse(mouse(kind, at), Instant::now());
}

/// Down at `from`, through `through`, up at the last of them.
fn drag(app: &mut App, from: (u16, u16), through: &[(u16, u16)]) {
    press(app, MouseEventKind::Down(MouseButton::Left), from);
    for at in through {
        press(app, MouseEventKind::Drag(MouseButton::Left), *at);
    }
    let up = through.last().copied().unwrap_or(from);
    press(app, MouseEventKind::Up(MouseButton::Left), up);
}

/// Where `text` ends, as the column of its last character.
fn end_of(screen: &str, text: &str) -> (u16, u16) {
    let (col, row) = spot(screen, text);
    (col + text.chars().count() as u16 - 1, row)
}

const PARAGRAPH: &str = "alpha bravo charlie delta echo foxtrot golf hotel india juliett \
    kilo lima mike november oscar papa quebec romeo sierra tango";

#[test]
fn dragging_over_wrapped_notes_copies_them_as_one_line() {
    let mut f = fixture();
    open_with_notes(&mut f, &format!("{PARAGRAPH}\n\nlast line"));
    let s = render(&mut f.app, W, H);
    let (_, first) = spot(&s, "alpha");
    let (_, last) = spot(&s, "tango");
    assert!(last > first, "the paragraph wraps: {s}");

    drag(
        &mut f.app,
        spot(&s, "alpha"),
        &[spot(&s, "golf"), end_of(&s, "last line")],
    );
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some(format!("{PARAGRAPH}\n\nlast line").as_str())
    );
    assert_eq!(
        f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Copied")
    );
    // Once.
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn a_selection_can_start_and_end_inside_words() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "bravo");
    let (end, end_row) = spot(&s, "delta");
    drag(&mut f.app, (col + 2, row), &[(end + 2, end_row)]);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("avo charlie del"));
}

#[test]
fn the_title_and_the_fields_copy_without_their_layout() {
    let mut f = fixture();
    open_with_notes(&mut f, "");
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "○ due today");
    // Past the end of the row.
    let right = f.app.frame_map().detail.unwrap().right() - 3;
    drag(&mut f.app, (col, row), &[(right, spot(&s, "project").1)]);
    let copied = f.app.take_clipboard().unwrap();
    let lines: Vec<&str> = copied.lines().collect();
    assert_eq!(lines[0], "○ due today");
    assert!(lines[1].chars().all(|c| c == '─'), "{copied:?}");
    assert!(lines[2].starts_with("id"), "{copied:?}");
    assert_eq!(lines[3], "project  nudo");
}

#[test]
fn a_click_alone_selects_and_copies_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    drag(&mut f.app, spot(&s, "bravo"), &[]);
    assert_eq!(f.app.take_clipboard(), None);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(!reversed(&mut f.app, spot(&s, "bravo")));
}

#[test]
fn a_drag_that_starts_in_the_list_selects_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    drag(&mut f.app, spot(&s, "late one"), &[spot(&s, "bravo")]);
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn the_selection_shows_reversed_until_the_next_click_or_key() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    drag(&mut f.app, spot(&s, "bravo"), &[end_of(&s, "charlie")]);
    assert!(reversed(&mut f.app, spot(&s, "charlie")));
    assert!(!reversed(&mut f.app, spot(&s, "alpha")));
    assert!(!reversed(&mut f.app, spot(&s, "delta")));

    f.app.handle_key(key(KeyCode::Down));
    assert!(!reversed(&mut f.app, spot(&s, "charlie")));
}

#[test]
fn dragging_past_the_bottom_scrolls_the_detail_and_keeps_selecting() {
    let mut f = fixture();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    open_with_notes(&mut f, &notes.join("\n"));
    let s = render(&mut f.app, W, H);
    assert!(!s.contains("line 30"));
    let detail = f.app.frame_map().detail.unwrap();
    let below = (spot(&s, "line 1").0, detail.bottom() + 1);
    press(
        &mut f.app,
        MouseEventKind::Down(MouseButton::Left),
        spot(&s, "line 1"),
    );
    for _ in 0..40 {
        press(&mut f.app, MouseEventKind::Drag(MouseButton::Left), below);
        render(&mut f.app, W, H);
    }
    press(&mut f.app, MouseEventKind::Up(MouseButton::Left), below);
    assert!(render(&mut f.app, W, H).contains("line 30"));
    assert_eq!(f.app.take_clipboard(), Some(notes.join("\n")));
}

/// Whether the cell at `at` is drawn reversed.
fn reversed(app: &mut App, (x, y): (u16, u16)) -> bool {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer()[(x, y)]
        .modifier
        .contains(Modifier::REVERSED)
}

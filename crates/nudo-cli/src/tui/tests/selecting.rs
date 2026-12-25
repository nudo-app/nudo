//! Selecting text in the detail with the mouse.

use ratatui::style::Modifier;

use super::*;

/// Room for the detail beside the list, and for its notes below the fields.
const W: u16 = 127;
const H: u16 = 50;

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
    (col + u16::try_from(text.chars().count()).unwrap() - 1, row)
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
fn dragging_over_a_wrapped_comment_copies_its_text() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments = vec![comment(f.today, PARAGRAPH, local_noon(TODAY))];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let s = render(&mut f.app, W, H);
    let (_, first) = spot(&s, "alpha");
    let (_, last) = spot(&s, "tango");
    assert!(last > first, "the comment wraps: {s}");

    drag(&mut f.app, spot(&s, "alpha"), &[end_of(&s, "tango")]);
    assert_eq!(f.app.take_clipboard().as_deref(), Some(PARAGRAPH));
}

#[test]
fn dragging_over_paragraphs_of_a_comment_leaves_its_indent_out() {
    let mut f = fixture();
    let body = "first paragraph\n\nsecond one\nthird line";
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments = vec![comment(f.today, body, local_noon(TODAY))];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let s = render(&mut f.app, W, H);

    drag(&mut f.app, spot(&s, "first"), &[end_of(&s, "third line")]);
    let copied = f.app.take_clipboard().unwrap();
    assert!(
        copied.lines().all(|line| !line.starts_with(' ')),
        "{copied:?}"
    );
    assert!(
        copied.starts_with("first paragraph\n\nsecond one"),
        "{copied:?}"
    );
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
    let right = f.app.frame_map().detail().unwrap().area.right() - 3;
    drag(&mut f.app, (col, row), &[(right, spot(&s, "project").1)]);
    let copied = f.app.take_clipboard().unwrap();
    let lines: Vec<&str> = copied.lines().collect();
    assert_eq!(lines[0], "○ due today");
    // The borders of the table are drawing: nothing of them is copied.
    assert!(lines[1].starts_with("id       "), "{copied:?}");
    assert_eq!(lines[2], "project   nudo");
    assert!(!copied.contains(['│', '─', '╭', '├']), "{copied:?}");
}

#[test]
fn the_waiting_label_copies_like_the_depends_one() {
    let mut f = fixture();
    super::dependencies::open_with_dependencies(&mut f);
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "waiting   │");
    let tag = format!("[{}]", nudo_core::model::short_id(&f.late));
    let right = f.app.frame_map().detail().unwrap().area.right() - 3;
    drag(&mut f.app, (col, row), &[(right, row)]);
    let copied = f.app.take_clipboard().unwrap();
    assert!(
        copied.contains(&format!("waiting   {tag} late one")),
        "{copied:?}"
    );
}

#[test]
fn a_dependency_with_a_wrapped_title_copies_as_its_id_and_its_whole_title() {
    let mut f = fixture();
    let title = "A dependency whose title is long enough to wrap inside its own cell of the table";
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title = title.into();
    set_tasks(&mut f.app, tasks);
    super::dependencies::open_with_dependencies(&mut f);
    let s = render(&mut f.app, W, H);
    let tag = format!("[{}]", nudo_core::model::short_id(&f.late));
    drag(
        &mut f.app,
        spot(&s, &tag),
        &[end_of(&s, "│           │ cell of the table")],
    );
    assert_eq!(
        f.app.take_clipboard().unwrap(),
        format!("{tag} {title}"),
        "no border in the copy"
    );
}

#[test]
fn dragging_over_a_wrapped_subtask_copies_its_id_and_its_title() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.title = "wrapped ".repeat(20);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('i')));
    // Narrower than the detail beside the list, so the subtask shows only here.
    let s = render(&mut f.app, 79, 30);
    let id = nudo_core::model::short_id(&f.child);
    let tag = format!("[{id}]");
    let rows: Vec<&str> = s.lines().filter(|l| l.contains("wrapped")).collect();
    assert!(rows.len() > 1, "the title wraps: {s}");
    let (last_row, last) = s
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("wrapped"))
        .last()
        .expect("the last row of the title");
    let (start, row) = spot(&s, &tag);
    let end = u16::try_from(last.chars().count() - 1).unwrap();
    let last_row = u16::try_from(last_row).unwrap();

    drag(&mut f.app, (start, row), &[(end, last_row)]);
    let copied = f.app.take_clipboard().unwrap();
    let title = "wrapped ".repeat(20);
    let title = title.trim_end();
    assert_eq!(copied, format!("{tag} {title}"), "{copied:?}");
}

#[test]
fn dragging_over_a_subtask_whose_title_starts_after_its_id_copies_its_title() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('i')));
    // The width of a line of the detail: the panel's frame and its margins take four
    // columns of it.
    render(&mut f.app, 70, 40);
    let area = f.app.frame_map().detail().expect("the detail").area;
    let line = usize::from(area.width) - 4;
    // A first word that fits a whole line of the detail, but not the room the id leaves
    // on the first one: the title then starts on the second row.
    let word = "w".repeat(line - 3);
    let title = format!("{word} and the rest of the title");
    let mut tasks = f.app.data().tasks().to_vec();
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.title = title.clone();
    set_tasks(&mut f.app, tasks);

    let s = render(&mut f.app, 70, 40);
    let id = nudo_core::model::short_id(&f.child);
    let tag = format!("[{id}]");
    let (start, row) = spot(&s, &tag);
    let first = s.lines().nth(usize::from(row)).expect("the row of the id");
    let after = first.split(&tag).nth(1).expect("the id");
    assert!(
        after.trim_end_matches('│').trim().is_empty(),
        "the id is alone on its row: {first:?}"
    );
    let (end, last_row) = end_of(&s, "the rest of the title");

    drag(&mut f.app, (start, row), &[(end, last_row)]);
    let copied = f.app.take_clipboard().unwrap();
    assert_eq!(copied, format!("{tag} {title}"), "{copied:?}");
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
fn a_drag_that_starts_in_the_list_off_its_text_selects_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    // On the check, which is layout, not text.
    let (x, y) = spot(&s, "late one");
    drag(&mut f.app, (x - 2, y), &[spot(&s, "bravo")]);
    assert_eq!(f.app.take_clipboard(), None);
}

/// The short id of a task, in brackets as the list shows it.
fn tag(f: &Fixture, id: nudo_core::model::TaskId) -> String {
    let task = f.app.data().tasks().iter().find(|t| t.id == id).unwrap();
    format!("[{}]", task.short_id())
}

/// The screen without what is right of the list, when the detail is open beside it.
fn list_only(screen: &str) -> String {
    let rows: Vec<String> = screen
        .lines()
        .map(|line| line.chars().take(79).collect())
        .collect();
    rows.join("\n")
}

fn copied(f: &mut Fixture) -> Option<String> {
    f.app.take_clipboard()
}

#[test]
fn dragging_over_a_list_task_copies_its_id() {
    let mut f = fixture();
    f.app.set_ids(true);
    let s = render(&mut f.app, W, H);
    let tag = tag(&f, f.late);
    drag(&mut f.app, spot(&s, &tag), &[end_of(&s, &tag)]);
    assert_eq!(copied(&mut f).as_deref(), Some(tag.as_str()));
    assert_eq!(
        f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Copied")
    );

    // Through the title too.
    let s = list_only(&render(&mut f.app, W, H));
    drag(&mut f.app, spot(&s, &tag), &[end_of(&s, "late one")]);
    assert_eq!(copied(&mut f), Some(format!("{tag} late one")));
}

#[test]
fn dragging_over_a_wrapped_list_title_copies_it_as_one_line() {
    let mut f = fixture();
    f.app.set_ids(true);
    let title = "alpha bravo charlie delta echo foxtrot golf hotel india juliett";
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title = title.into();
    set_tasks(&mut f.app, tasks);
    // No room for the detail: the list takes the whole width.
    let s = render(&mut f.app, 40, H);
    let (_, first) = spot(&s, "alpha");
    let (_, last) = spot(&s, "juliett");
    assert!(last > first, "the title wraps: {s}");
    let tag = tag(&f, f.late);
    let mut terminal = Terminal::new(TestBackend::new(40, H)).unwrap();
    draw(&mut terminal, &mut f.app);
    drag(&mut f.app, spot(&s, &tag), &[end_of(&s, "juliett")]);
    assert_eq!(copied(&mut f), Some(format!("{tag} {title}")));
}

#[test]
fn dragging_over_a_list_title_that_starts_after_its_id_copies_a_space_between() {
    let mut f = fixture();
    f.app.set_ids(true);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title = "abcdefghijklmnopqrstuvw xyz".into();
    set_tasks(&mut f.app, tasks);
    let s = render(&mut f.app, 32, H);
    let tag = tag(&f, f.late);
    let (_, id_row) = spot(&s, &tag);
    assert_eq!(
        id_row + 1,
        spot(&s, "abcdefghijklm").1,
        "the title wraps: {s}"
    );
    drag(&mut f.app, spot(&s, &tag), &[end_of(&s, "xyz")]);
    assert_eq!(
        copied(&mut f),
        Some(format!("{tag} abcdefghijklmnopqrstuvw xyz"))
    );
}

#[test]
fn dragging_over_a_list_task_in_a_global_view_leaves_its_project_out() {
    let mut f = fixture();
    f.app.set_ids(true);
    f.app.handle_key(key(KeyCode::Char('3')));
    let s = list_only(&render(&mut f.app, W, H));
    let tag = tag(&f, f.late);
    assert!(s.contains(&format!("nudo › {tag} late one")), "{s}");
    drag(&mut f.app, spot(&s, &tag), &[end_of(&s, "late one")]);
    assert_eq!(copied(&mut f), Some(format!("{tag} late one")));
    // The project is layout: a drag that starts on it selects nothing.
    let s = list_only(&render(&mut f.app, W, H));
    let (x, y) = spot(&s, &tag);
    drag(&mut f.app, (x - 4, y), &[end_of(&s, "late one")]);
    assert_eq!(copied(&mut f), None);
}

#[test]
fn dragging_past_a_list_task_stays_within_it() {
    let mut f = fixture();
    let s = render(&mut f.app, W, H);
    drag(
        &mut f.app,
        spot(&s, "late one"),
        &[spot(&s, "someday"), (W - 1, H - 1)],
    );
    assert_eq!(copied(&mut f).as_deref(), Some("late one"));
    // And above it.
    let s = list_only(&render(&mut f.app, W, H));
    drag(&mut f.app, end_of(&s, "someday"), &[(0, 0)]);
    assert_eq!(copied(&mut f).as_deref(), Some("someday"));
}

#[test]
fn with_the_ids_hidden_a_list_drag_copies_only_the_title() {
    let mut f = fixture();
    assert!(!f.app.chrome().ids());
    let s = render(&mut f.app, W, H);
    let (x, y) = spot(&s, "late one");
    // From the check, which is layout, nothing is selected.
    drag(&mut f.app, (x - 2, y), &[end_of(&s, "late one")]);
    assert_eq!(copied(&mut f), None);
    drag(&mut f.app, (x, y), &[end_of(&s, "late one")]);
    assert_eq!(copied(&mut f).as_deref(), Some("late one"));
}

#[test]
fn a_click_on_a_list_task_still_selects_and_opens_it() {
    let mut f = fixture();
    let s = render(&mut f.app, W, H);
    let (x, y) = spot(&s, "next week");
    drag(&mut f.app, (x + 1, y), &[]);
    assert_eq!(copied(&mut f), None);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.detail().task(), Some(f.later));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
}

#[test]
fn a_list_selection_is_not_drawn_in_the_detail() {
    let mut f = fixture();
    let s = render(&mut f.app, W, H);
    // `due today` is in the list and, once selected, open beside it.
    let list = spot(&s, "due today");
    // Long enough ago for the drag not to be the second click of a double one.
    let before = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
    tap(&mut f.app, list, before);
    let s = render(&mut f.app, W, H);
    let list_screen = list_only(&s);
    let in_list = spot(&list_screen, "due today");
    let beside: Vec<String> = (s.lines())
        .map(|line| {
            format!(
                "{}{}",
                " ".repeat(79),
                line.chars().skip(79).collect::<String>()
            )
        })
        .collect();
    let in_detail = spot(&beside.join("\n"), "due today");
    assert_ne!(in_list, in_detail);
    drag(&mut f.app, in_list, &[end_of(&list_screen, "due today")]);
    assert!(!reversed(&mut f.app, in_detail), "the detail's title");
    assert!(reversed(&mut f.app, in_list), "the list's title");
}

#[test]
fn a_list_drag_does_not_scroll_the_list() {
    let mut f = fixture();
    let before = list_only(&render(&mut f.app, W, 12));
    press(
        &mut f.app,
        MouseEventKind::Down(MouseButton::Left),
        spot(&before, "late one"),
    );
    for y in [11, 11, 0, 0] {
        press(&mut f.app, MouseEventKind::Drag(MouseButton::Left), (60, y));
    }
    let during = list_only(&render(&mut f.app, W, 12));
    assert_eq!(spot(&during, "late one"), spot(&before, "late one"));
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
    let detail = f.app.frame_map().detail().unwrap().area;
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
    // Down to the end of the text: the box of the comments' header after the notes is
    // layout and adds nothing.
    let copied = f.app.take_clipboard().unwrap();
    assert_eq!(copied, notes.join("\n"), "{copied:?}");
}

#[test]
fn dragging_past_the_top_scrolls_the_detail_back_and_keeps_selecting() {
    let mut f = fixture();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    open_with_notes(&mut f, &notes.join("\n"));
    let s = render(&mut f.app, W, H);
    let detail = f.app.frame_map().detail().unwrap().area;
    let (x, _) = spot(&s, "line 1");
    let (below, above) = ((x, detail.bottom() + 1), (x, 0));
    press(
        &mut f.app,
        MouseEventKind::Down(MouseButton::Left),
        spot(&s, "line 1"),
    );
    for at in [below, above] {
        for _ in 0..40 {
            press(&mut f.app, MouseEventKind::Drag(MouseButton::Left), at);
            render(&mut f.app, W, H);
        }
    }
    assert_eq!(f.app.detail_scroll(), Some(0));
    press(&mut f.app, MouseEventKind::Up(MouseButton::Left), above);
    // From the start of the detail to where the drag started.
    let copied = f.app.take_clipboard().unwrap();
    assert!(copied.starts_with("○ due today\n"), "{copied:?}");
    assert!(copied.ends_with("\nl"), "{copied:?}");
}

#[test]
fn only_dragging_past_the_first_or_the_last_row_of_the_detail_scrolls_it() {
    let mut f = fixture();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    open_with_notes(&mut f, &notes.join("\n"));
    let s = render(&mut f.app, W, H);
    let inner = f.app.frame_map().detail_text().unwrap().inner;
    let x = spot(&s, "line 1").0;
    let drag_to = |f: &mut Fixture, y| {
        press(&mut f.app, MouseEventKind::Drag(MouseButton::Left), (x, y));
        render(&mut f.app, W, H);
        f.app.detail_scroll().unwrap()
    };
    press(
        &mut f.app,
        MouseEventKind::Down(MouseButton::Left),
        spot(&s, "line 1"),
    );
    // The row just below the text, where the frame is.
    for scroll in 1..=3 {
        assert_eq!(drag_to(&mut f, inner.bottom()), scroll);
    }
    // The last and the first rows of the text.
    assert_eq!(drag_to(&mut f, inner.bottom() - 1), 3);
    assert_eq!(drag_to(&mut f, inner.y), 3);
    // The row just above it.
    assert_eq!(drag_to(&mut f, inner.y - 1), 2);
}

#[test]
fn dragging_up_past_the_right_edge_starts_at_the_last_column_of_the_row() {
    let mut f = fixture();
    open_with_notes(&mut f, &"x".repeat(300));
    let s = render(&mut f.app, W, H);
    let inner = f.app.frame_map().detail_text().unwrap().inner;
    let (col, first) = spot(&s, "xxx");
    let width = usize::from(inner.width);
    let second = s.lines().nth(usize::from(first) + 1).unwrap();
    assert_eq!(
        second.matches('x').count(),
        width,
        "the rows fill the detail: {s}"
    );
    // From the first x of the third row, up and out of the detail on the right of the
    // first one: its last x, all of the second row and the first x of the third.
    drag(&mut f.app, (col, first + 2), &[(inner.right() + 3, first)]);
    assert_eq!(f.app.take_clipboard(), Some("x".repeat(width + 2)));
}

#[test]
fn a_drag_once_the_button_came_up_changes_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    drag(&mut f.app, spot(&s, "bravo"), &[end_of(&s, "charlie")]);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("bravo charlie"));
    let selected = f.app.detail_selection(f.today).copied();
    assert!(selected.is_some());

    // With no press before it.
    press(
        &mut f.app,
        MouseEventKind::Drag(MouseButton::Left),
        spot(&s, "delta"),
    );
    assert_eq!(f.app.detail_selection(f.today).copied(), selected);
    press(
        &mut f.app,
        MouseEventKind::Up(MouseButton::Left),
        spot(&s, "delta"),
    );
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn a_press_on_the_frame_of_the_detail_moves_the_focus_there_and_selects_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    let s = render(&mut f.app, W, H);
    let detail = f.app.frame_map().detail().unwrap().area;
    drag(&mut f.app, (detail.x, detail.y), &[spot(&s, "charlie")]);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.take_clipboard(), None);
    assert!(!reversed(&mut f.app, spot(&s, "bravo")));
}

#[test]
fn dragging_over_the_blank_after_a_line_copies_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, "alpha");
    let s = render(&mut f.app, W, H);
    let (end, row) = end_of(&s, "alpha");
    drag(&mut f.app, (end + 3, row), &[(end + 6, row)]);
    assert_eq!(f.app.take_clipboard(), None);
    assert!(f.app.chrome().status().is_none());
    assert_eq!(f.app.detail_selection(f.today), None);
}

/// A press and a release at `at`, at `now`.
fn tap(app: &mut App, at: (u16, u16), now: Instant) {
    app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now);
    app.handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), at), now);
}

/// Two taps at `at`, `apart` from each other.
fn taps(app: &mut App, at: (u16, u16), apart: Duration) -> Instant {
    let now = Instant::now();
    tap(app, at, now);
    tap(app, at, now + apart);
    now + apart
}

const QUICK: Duration = Duration::from_millis(100);

#[test]
fn a_double_click_on_a_word_of_the_notes_selects_and_copies_it() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "charlie");
    taps(&mut f.app, (col + 3, row), QUICK);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("charlie"));
    assert_eq!(
        f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Copied")
    );
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(reversed(&mut f.app, spot(&s, "charlie")));
    assert!(reversed(&mut f.app, end_of(&s, "charlie")));
    assert!(!reversed(&mut f.app, end_of(&s, "bravo")));
    assert!(!reversed(&mut f.app, spot(&s, "delta")));
}

#[test]
fn a_double_click_on_a_word_of_the_title_copies_only_that_word() {
    let mut f = fixture();
    open_with_notes(&mut f, "");
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "○ due today");
    // On the `o` of `today`.
    taps(&mut f.app, (col + 7, row), QUICK);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("today"));
}

#[test]
fn a_double_click_on_the_blank_after_a_line_copies_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, "alpha");
    let s = render(&mut f.app, W, H);
    let (end, row) = end_of(&s, "alpha");
    taps(&mut f.app, (end + 3, row), QUICK);
    assert_eq!(f.app.take_clipboard(), None);
    assert!(f.app.chrome().status().is_none());
    assert_eq!(f.app.detail_selection(f.today), None);
}

#[test]
fn a_double_click_below_the_last_row_copies_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, "alpha");
    let s = render(&mut f.app, W, H);
    let inner = f.app.frame_map().detail_text().unwrap().inner;
    let (col, row) = spot(&s, "alpha");
    assert!(row + 2 < inner.bottom(), "{s}");
    taps(&mut f.app, (col, inner.bottom() - 1), QUICK);
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn two_slow_clicks_copy_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    taps(&mut f.app, spot(&s, "charlie"), Duration::from_millis(500));
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn quick_clicks_on_two_words_copy_nothing() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    let now = Instant::now();
    tap(&mut f.app, spot(&s, "bravo"), now);
    tap(&mut f.app, spot(&s, "charlie"), now + QUICK);
    assert_eq!(f.app.take_clipboard(), None);
    // Nor on two cells of the same word.
    let (col, row) = spot(&s, "delta");
    tap(&mut f.app, (col, row), now + QUICK * 2);
    tap(&mut f.app, (col + 1, row), now + QUICK * 3);
    assert_eq!(f.app.take_clipboard(), None);
}

#[test]
fn a_third_quick_click_starts_over() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    let at = spot(&s, "charlie");
    let then = taps(&mut f.app, at, QUICK);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("charlie"));
    tap(&mut f.app, at, then + QUICK);
    assert_eq!(f.app.take_clipboard(), None);
    assert_eq!(f.app.detail_selection(f.today), None);
    assert!(!reversed(&mut f.app, at));
    // And a fourth one makes a double click again.
    tap(&mut f.app, at, then + QUICK * 2);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("charlie"));
}

#[test]
fn a_drag_from_a_double_click_extends_from_the_word() {
    let mut f = fixture();
    open_with_notes(&mut f, PARAGRAPH);
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "charlie");
    let now = Instant::now();
    tap(&mut f.app, (col + 3, row), now);
    let down = MouseEventKind::Down(MouseButton::Left);
    f.app.handle_mouse(mouse(down, (col + 3, row)), now + QUICK);
    press(
        &mut f.app,
        MouseEventKind::Drag(MouseButton::Left),
        end_of(&s, "delta"),
    );
    press(
        &mut f.app,
        MouseEventKind::Up(MouseButton::Left),
        end_of(&s, "delta"),
    );
    assert_eq!(f.app.take_clipboard().as_deref(), Some("charlie delta"));
}

/// Whether the cell at `at` is drawn reversed.
fn reversed(app: &mut App, (x, y): (u16, u16)) -> bool {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer()[(x, y)]
        .modifier
        .contains(Modifier::REVERSED)
}

#[test]
fn a_selection_in_a_scrolled_detail_is_reversed_on_screen() {
    let mut f = fixture();
    let notes: Vec<String> = (1..=120).map(|i| format!("line {i}")).collect();
    open_with_notes(&mut f, &notes.join("\n\n"));
    let s = render(&mut f.app, W, H);
    press(
        &mut f.app,
        MouseEventKind::Down(MouseButton::Left),
        spot(&s, "line 1"),
    );
    // The detail scrolls far past where the selection starts.
    f.app.set_detail_scroll(100);
    let s = render(&mut f.app, W, H);
    assert!(!s.contains("line 1\n"), "{s}");
    let head = spot(&s, "line 55");
    press(&mut f.app, MouseEventKind::Drag(MouseButton::Left), head);
    press(&mut f.app, MouseEventKind::Up(MouseButton::Left), head);
    // The rows before the head are reversed, though the anchor is long off screen, and
    // the ones after it are not.
    assert!(reversed(&mut f.app, spot(&s, "line 52")));
    assert!(reversed(&mut f.app, spot(&s, "line 54")));
    assert!(!reversed(&mut f.app, spot(&s, "line 57")));
}

#[test]
fn dragging_over_a_table_copies_its_rows_as_drawn() {
    let mut f = fixture();
    open_with_notes(
        &mut f,
        "| Item | Qty |\n|---|--:|\n| milk | 2 |\n| eggs | 12 |\n\nafter",
    );
    let s = render(&mut f.app, W, H);
    assert!(s.contains("│ Item │ Qty │"), "{s}");
    drag(&mut f.app, spot(&s, "┌──────┬"), &[end_of(&s, "after")]);
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some(
            "┌──────┬─────┐\n│ Item │ Qty │\n├──────┼─────┤\n│ milk │   2 │\n\
             ├──────┼─────┤\n│ eggs │  12 │\n└──────┴─────┘\n\nafter"
        )
    );
}

#[test]
fn the_title_copies_without_the_labels_beside_it() {
    use nudo_core::config::Density;

    let mut f = fixture();
    super::labels::give_labels(&mut f.app, f.today, &[("bug", "d93f0b")]);
    f.app.set_density(Density::Comfortable);
    open_with_notes(&mut f, "");
    let s = render(&mut f.app, W, H);
    let (col, row) = spot(&s, "○ due today");
    assert!(s.lines().nth(row.into()).unwrap().contains("bug"), "{s}");
    let right = f.app.frame_map().detail().unwrap().area.right() - 3;
    drag(&mut f.app, (col, row), &[(right, row)]);
    assert_eq!(f.app.take_clipboard().unwrap(), "○ due today");
}

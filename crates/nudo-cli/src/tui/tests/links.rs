//! Links between tasks in the detail: the short ids written in a task's notes and comments
//! that name another loaded task are underlined, and the frame keeps where each one is. A
//! click on one, or `enter` on the one `]`/`[` chose, opens that task itself: selected in
//! the list when it shows it, and alone in the detail otherwise. `-` goes back.

use nudo_core::model::{StageId, short_id};
use ratatui::style::Modifier;

use crate::tui::app::DetailItem;
use crate::tui::app::select::{LinkTo, Point};

use super::*;

/// Room for the detail beside the list.
const W: u16 = 120;
const H: u16 = 40;

/// The id of the loaded task with this title.
fn id_of(app: &App, title: &str) -> TaskId {
    app.data()
        .tasks()
        .iter()
        .find(|t| t.title == title)
        .unwrap_or_else(|| panic!("no task {title:?}"))
        .id
}

/// Opens `due today` beside the list with these notes and one comment.
fn open_with(f: &mut Fixture, notes: &str, comment_body: &str) {
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = notes.into();
    task.comments = vec![comment(f.today, comment_body, local_noon(TODAY))];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
}

/// Draws the app and gives the screen's buffer.
fn drawn(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer().clone()
}

/// Whether every cell of the first `text` on screen at or after row `from` is underlined.
fn underlined(buffer: &Buffer, text: &str, from: u16) -> bool {
    let screen = buffer_text(buffer);
    let rest: String = screen
        .lines()
        .skip(usize::from(from))
        .collect::<Vec<_>>()
        .join("\n");
    let (x, y) = spot(&rest, text);
    let width = u16::try_from(text.len()).unwrap();
    (x..x + width).all(|x| {
        buffer[(x, y + from)]
            .modifier
            .contains(Modifier::UNDERLINED)
    })
}

#[test]
fn a_new_short_id_in_the_notes_is_underlined_in_the_next_frame() {
    let mut f = fixture();
    let late = short_id(&f.late);
    open_with(&mut f, "Nothing to link yet.", "A comment.");
    let buffer = drawn(&mut f.app);
    assert!(!underlined(&buffer, "Nothing", 0));

    // The notes change under the open task, as another client's edit reloads them.
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = format!("After {late}.");
    set_tasks(&mut f.app, tasks);
    let buffer = drawn(&mut f.app);
    assert!(underlined(&buffer, &late, 0), "{}", buffer_text(&buffer));

    // Another key with nothing changed keeps it so.
    f.press(KeyCode::Down);
    assert!(underlined(&drawn(&mut f.app), &late, 0));
}

#[test]
fn short_ids_of_loaded_tasks_are_underlined_in_notes_and_comments() {
    let mut f = fixture();
    let late = short_id(&f.late);
    let elsewhere_id = id_of(&f.app, "other today");
    let elsewhere = short_id(&elsewhere_id);
    let itself = short_id(&f.today);
    open_with(
        &mut f,
        &format!("After {late}, not decade nor {itself}.\n\n```\n{late} in a block\n```"),
        &format!("Also #{elsewhere}, in another project."),
    );
    let buffer = drawn(&mut f.app);
    let screen = buffer_text(&buffer);
    let (_, notes) = spot(&screen, "After");
    assert!(underlined(&buffer, &late, notes), "{screen}");
    assert!(!underlined(&buffer, "decade", notes));
    assert!(!underlined(&buffer, &itself, notes), "the open task itself");
    let (_, block) = spot(&screen, "in a block");
    assert!(!underlined(&buffer, &late, block), "inside a code block");
    let (_, comment) = spot(&screen, "Also #");
    assert!(underlined(&buffer, &elsewhere, comment));

    // The frame keeps where each link is and the task it names, row for row with the text.
    let text = f.app.frame_map().detail_text().expect("the detail's text");
    let named: Vec<&LinkTo> = text.links.iter().map(|link| &link.to).collect();
    assert_eq!(named, [&LinkTo::Task(f.late), &LinkTo::Task(elsewhere_id)]);
    for link in &text.links {
        let LinkTo::Task(task) = link.to else {
            panic!("a web link: {link:?}");
        };
        let piece = link.first();
        let at = |col| Point {
            row: piece.row,
            col,
        };
        assert_eq!(text.link_at(at(piece.from)), Some(&link.to));
        assert_eq!(text.link_at(at(piece.to - 1)), Some(&link.to));
        assert_eq!(text.link_at(at(piece.to)), None);
        let word = text.text().copy(at(piece.from), at(piece.to - 1));
        assert_eq!(word, short_id(&task));
    }
}

#[test]
fn a_short_id_as_the_address_of_a_markdown_link_is_not_a_task_link() {
    let mut f = fixture();
    let late = short_id(&f.late);
    open_with(&mut f, &format!("See [the blocker]({late})."), "");
    f.screen();
    let text = f.app.frame_map().detail_text().unwrap();
    assert_eq!(text.links.len(), 0, "{:?}", text.links);
}

#[test]
fn a_short_id_no_loaded_task_has_is_plain_text() {
    let mut f = fixture();
    open_with(&mut f, "Depends on 0f0f0f.", "And on 1e1e1e.");
    let buffer = drawn(&mut f.app);
    assert!(!underlined(&buffer, "0f0f0f", 0));
    assert!(!underlined(&buffer, "1e1e1e", 0));
    let text = f.app.frame_map().detail_text().unwrap();
    assert_eq!(text.links.len(), 0, "{:?}", text.links);
}

/// Gives `from` notes that name each of `targets` by short id, opens it beside the list
/// with the focus on it, and draws it.
fn open_naming(from: TaskId, targets: &[TaskId], f: &mut Fixture) {
    f.resize(W, H);
    let ids: Vec<String> = targets.iter().map(short_id).collect();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == from).unwrap();
    task.notes_md = format!("See {}.", ids.join(" and "));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, from);
    f.press(KeyCode::Right);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(from));
    f.screen();
}

/// Where the last frame drew the link to `task`, on screen.
fn link_cell(app: &App, task: TaskId) -> (u16, u16) {
    link_cell_to(app, &LinkTo::Task(task))
}

/// Where the last frame drew the start of the link to `to`, on screen.
pub(super) fn link_cell_to(app: &App, to: &LinkTo) -> (u16, u16) {
    let text = app.frame_map().detail_text().expect("the detail's text");
    let link = text.links.iter().find(|l| &l.to == to);
    let link = link.unwrap_or_else(|| panic!("no link to {to:?} in {:?}", text.links));
    let piece = link.first();
    let scroll = app.detail_scroll().unwrap();
    let x = text.inner.x + u16::try_from(piece.from).unwrap();
    let y = text.inner.y + u16::try_from(piece.row - scroll).unwrap();
    (x, y)
}

/// Presses the button at `from` and lets go of it at `to`, dragging there if they differ.
fn press_and_release(app: &mut App, from: (u16, u16), to: (u16, u16)) -> Option<Effect> {
    let now = Instant::now();
    app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), from), now);
    if from != to {
        app.handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), to), now);
    }
    app.handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), to), now)
}

/// Clicks the link to `task` in the open task, as last drawn.
fn click_link(task: TaskId, f: &mut Fixture) -> Option<Effect> {
    let at = link_cell(&f.app, task);
    press_and_release(&mut f.app, at, at)
}

fn status(app: &App) -> Option<&str> {
    app.chrome().status().map(|s| s.text.as_str())
}

/// Whether `id` is open in the detail, with the focus there, and selected in the list.
fn opened(app: &App, id: TaskId) -> bool {
    app.open_task().map(|t| t.id) == Some(id)
        && app.selected_task().map(|t| t.id) == Some(id)
        && app.focus() == Focus::Detail
}

/// Whether `id` is open alone in the detail, with the focus there and the list's selection
/// elsewhere.
fn alone(app: &App, id: TaskId) -> bool {
    app.open_task().map(|t| t.id) == Some(id)
        && app.selected_task().map(|t| t.id) != Some(id)
        && app.focus() == Focus::Detail
}

#[test]
fn clicking_a_link_opens_a_task_of_the_same_view() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    assert_eq!(click_link(f.late, &mut f), None);
    assert!(opened(&f.app, f.late));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn a_link_to_another_project_opens_the_task_alone_and_keeps_the_view() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[elsewhere], &mut f);
    assert_eq!(click_link(elsewhere, &mut f), None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert!(alone(&f.app, elsewhere));
    assert_eq!(status(&f.app), None);

    f.press(KeyCode::Char('\''));
    assert!(opened(&f.app, f.today));
}

#[test]
fn a_link_to_a_task_the_today_view_leaves_out_opens_it_alone() {
    let mut f = Fixture::standard().at_view(View::Today).build();
    let someday = id_of(&f.app, "someday");
    open_naming(f.today, &[someday], &mut f);
    click_link(someday, &mut f);
    assert_eq!(f.app.list().view(), View::Today);
    assert!(alone(&f.app, someday));
}

#[test]
fn a_link_to_a_subtask_opens_the_subtask_itself() {
    let mut f = fixture();
    open_naming(f.late, &[f.child], &mut f);
    click_link(f.child, &mut f);
    assert!(opened(&f.app, f.child), "selected and open");
    assert_eq!(f.app.detail_subtask(), None);

    f.press(KeyCode::Char('\''));
    assert!(opened(&f.app, f.late));
}

#[test]
fn a_link_to_a_hidden_recent_completed_task_opens_it_alone() {
    let built = Fixture::standard()
        .with_done(CompletedFilter::Hidden)
        .build();
    let mut f = with_recent_work(built);
    let done = id_of(&f.app, "done here yesterday");
    open_naming(f.today, &[done], &mut f);
    assert_eq!(click_link(done, &mut f), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert!(alone(&f.app, done));
}

#[test]
fn a_link_to_a_hidden_task_completed_today_opens_it_alone() {
    let built = Fixture::standard()
        .with_done(CompletedFilter::Hidden)
        .build();
    let mut f = with_recent_work(built);
    let done = id_of(&f.app, "done here today");
    open_naming(f.today, &[done], &mut f);
    assert_eq!(click_link(done, &mut f), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert!(alone(&f.app, done));
}

#[test]
fn a_link_to_an_older_completed_task_opens_it_alone_and_reloads_nothing() {
    let mut f = fixture();
    let finished = id_of(&f.app, "finished");
    open_naming(f.today, &[finished], &mut f);
    assert_eq!(click_link(finished, &mut f), None);
    assert_eq!(f.app.list().done(), CompletedFilter::DEFAULT);
    assert!(alone(&f.app, finished));
}

#[test]
fn a_link_to_a_task_the_search_hides_opens_it_alone_and_keeps_the_search() {
    let mut f = fixture();
    searched_for(&mut f, "due");
    found(&mut f.app, &["due today"]);
    open_naming(f.today, &[f.late], &mut f);
    assert!(f.app.searched());
    click_link(f.late, &mut f);
    assert!(f.app.searched());
    assert!(alone(&f.app, f.late));
    assert_eq!(status(&f.app), None);
}

#[test]
fn a_link_to_a_task_the_label_filter_hides_opens_it_alone_and_keeps_the_filter() {
    let mut f = fixture();
    super::labels::give_labels(&mut f.app, f.today, &[("bug", "d93f0b")]);
    f.app.set_label_filter(&["bug".to_string()]);
    open_naming(f.today, &[f.late], &mut f);
    click_link(f.late, &mut f);
    assert!(!f.app.label_filter().is_empty());
    assert!(alone(&f.app, f.late));
    assert_eq!(status(&f.app), None);
}

#[test]
fn a_link_to_a_task_in_a_folded_section_opens_it_alone_and_leaves_it_folded() {
    let mut f = fixture();
    f.select_header(SectionKey::Overdue);
    f.press(KeyCode::Char(' '));
    assert!(!titles(&f.app).contains(&"late one".to_string()));
    open_naming(f.today, &[f.late], &mut f);
    click_link(f.late, &mut f);
    assert!(alone(&f.app, f.late));
    assert!(!titles(&f.app).contains(&"late one".to_string()));
}

#[test]
fn a_link_to_a_task_gone_since_the_frame_moves_nothing() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    let at = link_cell(&f.app, f.late);
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != f.late);
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(press_and_release(&mut f.app, at, at), None);
    assert!(opened(&f.app, f.today));
    assert_eq!(status(&f.app), Some("That task is no longer here"));
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn dragging_over_a_link_selects_it_and_does_not_follow_it() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    let (x, y) = link_cell(&f.app, f.late);
    assert_eq!(press_and_release(&mut f.app, (x, y), (x + 5, y)), None);
    assert!(opened(&f.app, f.today));
    assert_eq!(f.app.take_clipboard(), Some(short_id(&f.late)));
}

#[test]
fn a_click_beside_a_link_or_below_the_text_follows_nothing() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    let (x, y) = link_cell(&f.app, f.late);
    assert_eq!(press_and_release(&mut f.app, (x - 1, y), (x - 1, y)), None);
    let below = (x, y + 10);
    assert_eq!(press_and_release(&mut f.app, below, below), None);
    assert!(opened(&f.app, f.today));
}

#[test]
fn going_back_returns_to_the_task_a_link_was_followed_from() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[elsewhere], &mut f);
    click_link(elsewhere, &mut f);
    assert!(alone(&f.app, elsewhere));

    assert_eq!(f.press(KeyCode::Char('\'')), None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert!(opened(&f.app, f.today));

    f.press(KeyCode::Char('\''));
    assert_eq!(status(&f.app), Some("No task link to go back from"));
    assert!(opened(&f.app, f.today));
}

#[test]
fn going_back_highlights_the_subtask_that_was_highlighted() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.app.highlight_subtask(Some(f.child));
    f.screen();
    click_link(f.late, &mut f);
    assert!(opened(&f.app, f.late));
    assert_eq!(f.app.detail_subtask(), None);

    f.press(KeyCode::Char('\''));
    assert!(opened(&f.app, f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

/// `today` open naming `late`, with its subtask highlighted, as drawn.
fn highlighted_subtask_beside_a_link() -> Fixture {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.app.highlight_subtask(Some(f.child));
    f.screen();
    f
}

#[test]
fn a_press_on_a_task_link_released_elsewhere_lets_go_of_the_subtask() {
    let mut f = highlighted_subtask_beside_a_link();
    let at = link_cell(&f.app, f.late);
    let now = Instant::now();
    f.app
        .handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    // Up on another cell with no drag in between.
    let elsewhere = (at.0 + 1, at.1);
    f.app
        .handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), elsewhere), now);
    assert_eq!(f.app.detail_subtask(), None);
    assert!(opened(&f.app, f.today));
}

#[test]
fn dragging_from_a_task_link_lets_go_of_the_subtask() {
    let mut f = highlighted_subtask_beside_a_link();
    let at = link_cell(&f.app, f.late);
    press_and_release(&mut f.app, at, (at.0 + 2, at.1));
    assert_eq!(f.app.detail_subtask(), None);
    assert!(opened(&f.app, f.today));
}

#[test]
fn going_back_to_a_task_gone_since_says_so() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    click_link(f.late, &mut f);
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != f.today);
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    f.press(KeyCode::Char('\''));
    assert_eq!(status(&f.app), Some("That task is no longer here"));
}

#[test]
fn going_back_with_no_link_followed_says_so() {
    let mut f = fixture();
    assert_eq!(f.press(KeyCode::Char('\'')), None);
    assert_eq!(status(&f.app), Some("No task link to go back from"));
}

/// The fixture listing every completed task, so that a completed hit of any day shows.
fn every_completed() -> Fixture {
    Fixture::standard().with_done(CompletedFilter::All).build()
}

/// A search whose hits are `due today`, whose notes name `target`, and `target`, a
/// completed task: `finished` if `loaded`, or else an older one of `project` that only
/// the search knows. The Completed section of the results is folded if `fold`. Returns
/// the target, with `due today` open beside the list.
fn searched_with_completed_hit(
    f: &mut Fixture,
    loaded: bool,
    project: ProjectId,
    fold: bool,
) -> TaskId {
    f.resize(W, H);
    let mut target = f.app.task(id_of(&f.app, "finished")).unwrap().clone();
    if !loaded {
        target.id = TaskId::now_v7();
        target.title = "found only".into();
        target.project_id = project;
    }
    let mut tasks = f.app.data().tasks().to_vec();
    let today = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    today.notes_md = format!("See {}.", short_id(&target.id));
    let today = today.clone();
    set_tasks(&mut f.app, tasks);
    searched_for(f, "x");
    found_tasks(&mut f.app, vec![today, target.clone()]);
    if fold {
        f.select_header(SectionKey::CompletedResults);
        f.press(KeyCode::Char(' '));
        assert!(!titles(&f.app).contains(&target.title));
    }
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.screen();
    target.id
}

#[test]
fn a_short_id_that_is_the_text_of_a_web_link_is_not_followed() {
    let mut f = fixture();
    f.resize(W, H);
    let late = short_id(&f.late);
    open_with(
        &mut f,
        &format!("Web [{late}](https://example.com/x), task {late}."),
        "",
    );
    let screen = f.screen();
    let (_, row) = spot(&screen, "Web ");
    let line = screen.lines().nth(usize::from(row)).unwrap();
    let web = u16::try_from(line[..line.find(&late).unwrap()].chars().count()).unwrap();
    let text = f.app.frame_map().detail_text().unwrap();
    let to: Vec<&LinkTo> = text.links.iter().map(|l| &l.to).collect();
    assert_eq!(
        to,
        [
            &LinkTo::Url(open_url("https://example.com/x")),
            &LinkTo::Task(f.late)
        ],
        "the web link, and only the bare short id as a task link"
    );
    assert_eq!(press_and_release(&mut f.app, (web, row), (web, row)), None);
    assert!(opened(&f.app, f.today));
    assert_eq!(
        f.app.take_link_to_open(),
        Some(open_url("https://example.com/x"))
    );
    assert_eq!(click_link(f.late, &mut f), None);
    assert!(opened(&f.app, f.late));
}

#[test]
fn a_link_to_a_search_hit_in_a_folded_section_keeps_the_search() {
    for loaded in [true, false] {
        let mut f = every_completed();
        let nudo = f.nudo;
        let target = searched_with_completed_hit(&mut f, loaded, nudo, true);
        assert_eq!(click_link(target, &mut f), None, "loaded: {loaded}");
        assert!(f.app.searched(), "loaded: {loaded}");
        assert_eq!(f.app.list().done(), CompletedFilter::All);
        assert!(alone(&f.app, target), "loaded: {loaded}");
        assert!(!titles(&f.app).contains(&"found only".to_string()));
        assert_eq!(status(&f.app), None);
    }
}

#[test]
fn a_link_to_a_search_hit_shown_opens_it_inside_the_search() {
    let mut f = every_completed();
    let nudo = f.nudo;
    let target = searched_with_completed_hit(&mut f, false, nudo, false);
    assert_eq!(click_link(target, &mut f), None);
    assert!(f.app.searched());
    assert!(opened(&f.app, target));
}

#[test]
fn a_link_to_a_task_only_a_search_found_that_the_list_cannot_show_opens_it_alone() {
    let mut f = every_completed();
    let other = f.other;
    // A completed task of another project: the results of this project leave it out.
    let target = searched_with_completed_hit(&mut f, false, other, false);
    assert_eq!(click_link(target, &mut f), None);
    assert!(f.app.searched());
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert!(alone(&f.app, target));
    assert_eq!(status(&f.app), None);
}

/// Whether the link to `task` is drawn reversed, as the chosen one is.
fn reversed(f: &mut Fixture, task: TaskId) -> bool {
    let buffer = drawn(&mut f.app);
    let (x, y) = link_cell(&f.app, task);
    buffer[(x, y)].modifier.contains(Modifier::REVERSED)
}

#[test]
fn f_and_shift_f_choose_the_links_in_turn_and_go_round() {
    let mut f = fixture();
    let (elsewhere, late) = (id_of(&f.app, "other today"), f.late);
    open_naming(f.today, &[late, elsewhere], &mut f);
    assert_eq!(f.app.detail().link(), None);
    assert!(!reversed(&mut f, late));

    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(0));
    assert!(reversed(&mut f, late));
    assert!(!reversed(&mut f, elsewhere));
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(1));
    assert!(reversed(&mut f, elsewhere));
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(0), "past the last, the first");
    f.press(KeyCode::Char('['));
    assert_eq!(f.app.detail().link(), Some(1), "before the first, the last");

    // From nothing chosen, `[` starts at the last one.
    f.press(KeyCode::Esc);
    assert_eq!(f.app.detail().link(), None);
    f.press(KeyCode::Char('['));
    assert_eq!(f.app.detail().link(), Some(1));
}

#[test]
fn enter_follows_the_chosen_link_and_minus_comes_back() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[f.late, elsewhere], &mut f);
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Char(']'));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert!(alone(&f.app, elsewhere));
    assert_eq!(
        f.app.detail().link(),
        None,
        "the task opens with nothing chosen"
    );

    f.press(KeyCode::Char('\''));
    assert!(opened(&f.app, f.today));
}

#[test]
fn enter_with_no_link_chosen_does_nothing() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(opened(&f.app, f.today));
    f.press(KeyCode::Char('\''));
    assert_eq!(status(&f.app), Some("No task link to go back from"));
}

#[test]
fn esc_lets_go_of_the_chosen_link_before_it_closes_the_task() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Esc);
    assert_eq!(f.app.detail().link(), None);
    assert!(f.app.detail_open());
    f.press(KeyCode::Esc);
    assert!(!f.app.detail_open());
}

#[test]
fn the_arrows_let_go_of_the_chosen_link() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail().link(), None);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

#[test]
fn a_chosen_link_takes_the_highlight_off_a_subtask() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.press(KeyCode::Char(']'));
    assert_eq!(
        f.app.detail_subtask(),
        None,
        "the keys for a task act on the open one"
    );
}

#[test]
fn a_task_with_no_links_says_so() {
    let mut f = fixture();
    open_naming(f.today, &[], &mut f);
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), None);
    assert_eq!(status(&f.app), Some("No links here"));
}

#[test]
fn f_in_the_list_chooses_a_link_in_the_open_task() {
    let mut f = fixture();
    open_naming(f.today, &[f.late], &mut f);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.detail().link(), Some(0));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(opened(&f.app, f.late));
}

#[test]
fn f_in_the_list_with_no_task_open_does_nothing_and_enter_opens_the_selected_one() {
    let mut f = fixture();
    assert!(!f.app.detail_open());
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(status(&f.app), None);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn a_link_to_a_completed_subtask_the_filter_hides_opens_it_and_leaves_the_filter() {
    let built = Fixture::standard()
        .with_done(CompletedFilter::Hidden)
        .build();
    let mut f = with_recent_work(built);
    let mut tasks = f.app.data().tasks().to_vec();
    let mut sub = task("sub yesterday", f.nudo, None, Some(f.today));
    sub.completed_at = Some(local_noon("2026-10-18"));
    tasks.push(sub);
    set_tasks(&mut f.app, tasks);
    let sub = id_of(&f.app, "sub yesterday");
    open_naming(f.late, &[sub], &mut f);
    assert_eq!(click_link(sub, &mut f), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert!(alone(&f.app, sub));
}

#[test]
fn a_link_to_an_old_completed_subtask_opens_it_and_changes_no_filter() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let mut sub = task("sub old", f.nudo, None, Some(f.today));
    sub.completed_at = Some(local_noon("2026-10-01"));
    tasks.push(sub);
    set_tasks(&mut f.app, tasks);
    let sub = id_of(&f.app, "sub old");
    open_naming(f.late, &[sub], &mut f);
    assert_eq!(click_link(sub, &mut f), None);
    assert_eq!(f.app.list().done(), CompletedFilter::DEFAULT);
    assert!(alone(&f.app, sub));
}

/// The subtask of `due today` open in the detail, as drawn.
fn subtask_open() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Down);
    f.press(KeyCode::Right);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    f.screen();
    f
}

#[test]
fn clicking_the_parents_id_in_a_subtask_opens_the_parent() {
    let mut f = subtask_open();
    let buffer = drawn(&mut f.app);
    assert!(
        underlined(&buffer, &short_id(&f.today), 0),
        "the parent's id is a link"
    );
    assert_eq!(click_link(f.today, &mut f), None);
    assert!(opened(&f.app, f.today));
    assert_ne!(
        f.app.open_task().map(|t| t.id),
        Some(f.child),
        "the subtask is not open any more"
    );
}

#[test]
fn going_back_from_the_parent_returns_to_the_subtask() {
    let mut f = subtask_open();
    let view = f.app.list().view();
    assert_eq!(click_link(f.today, &mut f), None);
    assert!(opened(&f.app, f.today));

    assert_eq!(f.press(KeyCode::Char('\'')), None);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.list().view(), view);
}

#[test]
fn f_chooses_the_parents_id_and_enter_follows_it() {
    let mut f = subtask_open();
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().item(), Some(DetailItem::Link(0)));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(opened(&f.app, f.today));
    assert_ne!(f.app.open_task().map(|t| t.id), Some(f.child));
}

/// The fixture's `due today` has no stage and two subtasks, `a subtask` and `its sibling`,
/// which are in stages; the factory view is on.
fn factory_with_staged_siblings() -> (Fixture, TaskId) {
    let mut f = fixture();
    let sibling = task("its sibling", f.nudo, None, Some(f.today));
    let sibling_id = sibling.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(sibling);
    for t in &mut tasks {
        if t.id == f.child || t.id == sibling_id {
            t.stage = Some(StageId::FLOW[1]);
        }
    }
    set_tasks(&mut f.app, tasks);
    f.press(KeyCode::Char('f'));
    assert!(f.app.list().factory());
    (f, sibling_id)
}

#[test]
fn in_the_factory_a_link_to_a_sibling_whose_parent_has_no_stage_opens_the_sibling() {
    let (mut f, sibling) = factory_with_staged_siblings();
    open_naming(f.child, &[sibling], &mut f);
    assert_eq!(click_link(sibling, &mut f), None);
    assert!(opened(&f.app, sibling), "{:?}", status(&f.app));
    assert!(f.app.list().factory());
    assert_eq!(status(&f.app), None);

    f.press(KeyCode::Char('\''));
    assert!(opened(&f.app, f.child));
}

#[test]
fn a_link_to_a_task_the_factory_hides_opens_it_alone() {
    let (mut f, _) = factory_with_staged_siblings();
    open_naming(f.child, &[f.today], &mut f);
    let view = f.app.list().view();
    assert_eq!(click_link(f.today, &mut f), None);
    assert!(alone(&f.app, f.today));
    assert!(f.app.list().factory());
    assert_eq!(f.app.list().view(), view);
    assert_eq!(status(&f.app), None);

    f.press(KeyCode::Char('\''));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
}

#[test]
fn outside_the_factory_a_link_to_a_sibling_opens_the_sibling() {
    let (mut f, sibling) = factory_with_staged_siblings();
    f.press(KeyCode::Char('f'));
    assert!(!f.app.list().factory());
    f.resize(40, H);
    open_naming(f.child, &[sibling], &mut f);
    click_link(sibling, &mut f);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(sibling));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn a_task_opened_by_a_link_stays_open_across_a_reload() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[elsewhere], &mut f);
    click_link(elsewhere, &mut f);
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert!(alone(&f.app, elsewhere));
}

#[test]
fn a_task_opened_by_a_link_goes_back_to_the_selection_when_the_keys_go_to_the_list() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[elsewhere], &mut f);
    click_link(elsewhere, &mut f);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn a_task_opened_by_a_link_closes_to_the_selection_when_it_is_deleted() {
    let mut f = fixture();
    let elsewhere = id_of(&f.app, "other today");
    open_naming(f.today, &[elsewhere], &mut f);
    click_link(elsewhere, &mut f);
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != elsewhere);
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn a_subtask_opened_by_a_link_closes_to_the_selection_not_its_parent_when_deleted() {
    let built = Fixture::standard()
        .with_done(CompletedFilter::Hidden)
        .build();
    let mut f = with_recent_work(built);
    let mut tasks = f.app.data().tasks().to_vec();
    let mut sub = task("sub yesterday", f.nudo, None, Some(f.today));
    sub.completed_at = Some(local_noon("2026-10-18"));
    tasks.push(sub);
    set_tasks(&mut f.app, tasks);
    let sub = id_of(&f.app, "sub yesterday");
    open_naming(f.late, &[sub], &mut f);
    click_link(sub, &mut f);
    assert!(alone(&f.app, sub));
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != sub);
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.late));
}

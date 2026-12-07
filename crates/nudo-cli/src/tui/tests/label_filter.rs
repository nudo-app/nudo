//! Filtering the list by labels: `L` or the header's button opens a picker of the labels
//! the view can show, a task must have every label checked, the labels show in the header,
//! and `esc`, the header's `✕` or unchecking them all clear the filter.

use super::labels::give_labels;
use super::*;
use crate::tui::app::frame_map::HeaderButton;

/// The rows of the open label picker.
fn picker_rows(app: &App) -> Vec<String> {
    match app.modal() {
        Modal::Labels(picker) => picker.shown(),
        other => panic!("no label picker: {other:?}"),
    }
}

/// Filters the list by these labels with the keys: `L`, then each name typed and checked.
fn filter_by(f: &mut Fixture, names: &[&str]) {
    assert_eq!(f.press(KeyCode::Char('L')), None);
    for name in names {
        type_text(&mut f.app, name);
        f.press(KeyCode::Tab);
        for _ in name.chars() {
            f.press(KeyCode::Backspace);
        }
    }
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

fn status(app: &App) -> Option<&str> {
    app.chrome().status().map(|s| s.text.as_str())
}

/// Where the header drew `button` in the last frame.
fn button_at(app: &App, button: HeaderButton) -> Option<(u16, u16)> {
    app.frame_map()
        .header
        .iter()
        .find(|(_, b)| *b == button)
        .map(|(area, _)| (area.x, area.y))
}

/// The standard fixture with `late one` labelled bug and ui, `next week` bug, and
/// `other today`, in the other project, BUG and ops.
fn labelled() -> Fixture {
    let mut f = fixture();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b"), ("ui", "fbca04")]);
    give_labels(&mut f.app, f.later, &[("bug", "d93f0b")]);
    let elsewhere = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "other today");
    let elsewhere = elsewhere.unwrap().id;
    give_labels(
        &mut f.app,
        elsewhere,
        &[("BUG", "0e8a16"), ("ops", "c5def5")],
    );
    f
}

#[test]
fn l_lists_the_labels_of_the_view_once_each() {
    let mut f = labelled();
    f.press(KeyCode::Char('L'));
    assert_eq!(picker_rows(&f.app), ["[ ] bug", "[ ] ui"], "the project's");
    f.press(KeyCode::Esc);
    f.press(KeyCode::Char('3'));
    f.press(KeyCode::Char('L'));
    assert_eq!(
        picker_rows(&f.app),
        ["[ ] bug", "[ ] ops", "[ ] ui"],
        "every project's, one per name ignoring case"
    );
    // Nothing is created from here.
    type_text(&mut f.app, "new");
    assert_eq!(picker_rows(&f.app), Vec::<String>::new());
}

#[test]
fn a_task_must_have_every_label_checked() {
    let mut f = labelled();
    filter_by(&mut f, &["bug"]);
    assert_eq!(titles(&f.app), ["late one", "next week"]);
    assert_eq!(status(&f.app), Some("Showing tasks labelled bug"));
    filter_by(&mut f, &["ui"]);
    assert_eq!(f.app.label_filter().names(), ["bug", "ui"]);
    assert_eq!(titles(&f.app), ["late one"]);
}

#[test]
fn subtasks_show_with_a_parent_that_matches_and_alone_when_they_match() {
    let mut f = fixture();
    give_labels(&mut f.app, f.today, &[("bug", "d93f0b")]);
    give_labels(&mut f.app, f.child, &[("docs", "c5def5")]);
    filter_by(&mut f, &["bug"]);
    assert_eq!(titles(&f.app), ["due today", "  a subtask"]);
    f.press(KeyCode::Esc);
    filter_by(&mut f, &["docs"]);
    assert_eq!(titles(&f.app), ["a subtask"]);
}

#[test]
fn the_filter_stays_across_views_reloads_and_searches() {
    let mut f = labelled();
    filter_by(&mut f, &["bug"]);
    f.press(KeyCode::Char('3'));
    assert_eq!(titles(&f.app), ["late one", "other today", "next week"]);
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["late one", "other today", "next week"]);
    searched_for(&mut f, "e");
    found(&mut f.app, &["late one", "someday", "next week"]);
    assert_eq!(titles(&f.app), ["late one", "next week"]);
}

#[test]
fn esc_clears_the_search_then_the_filter() {
    let mut f = labelled();
    filter_by(&mut f, &["bug"]);
    searched_for(&mut f, "late");
    found(&mut f.app, &["late one"]);
    f.press(KeyCode::Esc);
    assert!(!f.app.search_active());
    assert!(!f.app.label_filter().is_empty());
    f.press(KeyCode::Esc);
    assert!(f.app.label_filter().is_empty());
    assert_eq!(status(&f.app), Some("Label filter cleared"));
    assert_eq!(titles(&f.app).len(), 5);
}

#[test]
fn unchecking_every_label_clears_the_filter() {
    let mut f = labelled();
    filter_by(&mut f, &["bug"]);
    f.press(KeyCode::Char('L'));
    assert_eq!(picker_rows(&f.app), ["[x] bug", "[ ] ui"]);
    f.press(KeyCode::Char(' '));
    f.press(KeyCode::Enter);
    assert!(f.app.label_filter().is_empty());
    assert_eq!(titles(&f.app).len(), 5);
}

#[test]
fn filtering_never_waits_for_the_writes() {
    let mut f = labelled();
    assert!(!f.app.key_may_write(key(KeyCode::Char('L'))));
    f.press(KeyCode::Char('L'));
    assert!(!f.app.key_may_write(key(KeyCode::Enter)));
}

#[test]
fn the_header_shows_the_button_with_the_list_and_the_labels_always() {
    let mut f = Fixture::standard().with_size(50, 20).build();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b")]);
    let screen = f.screen();
    assert!(screen.contains("[labels]"), "{screen}");
    assert!(button_at(&f.app, HeaderButton::FilterLabels).is_some());
    assert!(button_at(&f.app, HeaderButton::ClearLabels).is_none());

    filter_by(&mut f, &["bug"]);
    let screen = f.screen();
    assert!(screen.contains("[labels]  bug   ✕"), "{screen}");
    assert!(button_at(&f.app, HeaderButton::ClearLabels).is_some());

    // The open task alone in a narrow window: the labels show, but not the buttons.
    f.focus(Focus::Detail);
    let screen = f.screen();
    let header = screen.lines().next().unwrap();
    assert!(header.starts_with(" nudo [git]  bug "), "{screen}");
    assert!(
        !header.contains("[labels]") && !header.contains('✕'),
        "{screen}"
    );
    assert_eq!(f.app.frame_map().header, []);
}

#[test]
fn labels_that_do_not_fit_are_counted_and_keep_the_clear_button() {
    let mut f = Fixture::standard().with_size(40, 20).build();
    let names = ["alpha-long-label", "beta-long-label", "gamma-long-label"];
    let labels: Vec<(&str, &str)> = names.iter().map(|n| (*n, "d93f0b")).collect();
    give_labels(&mut f.app, f.late, &labels);
    filter_by(&mut f, &names);
    let screen = f.screen();
    let header = screen.lines().nth(1).unwrap();
    assert_eq!(header, " ⚙ nudo [git]  [labels]  3 labels  ✕", "{screen}");
    assert!(button_at(&f.app, HeaderButton::ClearLabels).is_some());
}

#[test]
fn the_header_s_buttons_open_and_clear_the_filter() {
    let mut f = labelled();
    f.screen();
    let filter = button_at(&f.app, HeaderButton::FilterLabels).expect("the button");
    assert_eq!(click(&mut f.app, filter), None);
    assert_eq!(picker_rows(&f.app), ["[ ] bug", "[ ] ui"]);
    f.press(KeyCode::Char(' '));
    f.press(KeyCode::Enter);
    assert_eq!(titles(&f.app), ["late one", "next week"]);

    let screen = f.screen();
    let clear = button_at(&f.app, HeaderButton::ClearLabels).expect("the ✕");
    let line = screen.lines().nth(usize::from(clear.1)).unwrap();
    assert_eq!(
        line.chars().nth(usize::from(clear.0)),
        Some('✕'),
        "{screen}"
    );
    assert_eq!(click(&mut f.app, clear), None);
    assert!(f.app.label_filter().is_empty());
}

#[test]
fn with_icons_the_button_is_a_tag_and_the_labels_round_pills() {
    let mut f = Fixture::standard().with_icons().build();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b")]);
    let screen = f.screen();
    assert!(screen.contains(crate::tui::view::icons::TAG), "{screen}");
    assert!(!screen.contains("[labels]"), "{screen}");
    filter_by(&mut f, &["bug"]);
    let screen = f.screen();
    assert!(screen.contains("\u{e0b6}bug\u{e0b4}"), "{screen}");
}

#[test]
fn l_works_from_the_sidebar_and_the_open_task() {
    let mut f = labelled();
    f.focus(Focus::Sidebar);
    assert_eq!(f.press(KeyCode::Char('L')), None);
    assert_eq!(picker_rows(&f.app), ["[ ] bug", "[ ] ui"]);
    f.press(KeyCode::Esc);
    f.focus(Focus::Detail);
    assert_eq!(f.press(KeyCode::Char('L')), None);
    assert_eq!(picker_rows(&f.app), ["[ ] bug", "[ ] ui"]);
    f.press(KeyCode::Char(' '));
    f.press(KeyCode::Enter);
    assert_eq!(titles(&f.app), ["late one", "next week"]);
}

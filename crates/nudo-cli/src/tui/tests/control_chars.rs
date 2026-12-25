//! Control characters stored before the store refused them never reach the terminal.
//! ratatui drops every grapheme with a `Cc` character when it renders a span or a string,
//! so titles and notes need no escaping in the view; these tests fail if an upgrade
//! changes that. Project names go through `i18n::project_name`, which escapes them. The bidi
//! controls are dropped too, so a comment, where they are allowed, cannot reorder the rest of
//! the screen.

use super::*;

/// A title that sets the window title, clears the screen and paints fake red text.
const TITLE: &str = "a\u{1b}]0;pwned\u{7}b\u{1b}[2Jc\u{1b}[31mfake";
/// [`TITLE`] as ratatui draws it: without `ESC` and `BEL`.
const DRAWN_TITLE: &str = "a]0;pwnedb[2Jc[31mfake";

/// The fixture with [`TITLE`] on the task due today, control characters in its notes,
/// and the other project's name.
fn hostile_fixture() -> Fixture {
    let mut f = fixture();
    let id = f.other;
    edit_projects(&mut f.app, |projects| {
        let other = projects.iter_mut().find(|p| p.project.id == id);
        other.unwrap().project.name = "ot\u{1b}[8mher".into();
    });
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.title = TITLE.into();
    task.notes_md = "notes \u{1b}[2J here\n\u{9b}31mred\u{7}".into();
    set_tasks(&mut f.app, tasks);
    f
}

#[track_caller]
fn assert_no_control_characters(screen: &str) {
    let found: Vec<char> = screen
        .chars()
        .filter(|c| c.is_control() && *c != '\n')
        .collect();
    assert!(found.is_empty(), "{found:?} in:\n{screen}");
}

#[test]
fn the_list_and_the_sidebar_draw_no_control_characters() {
    let mut f = hostile_fixture();
    let screen = render(&mut f.app, 127, 30);
    assert!(screen.contains(DRAWN_TITLE), "{screen}");
    assert!(screen.contains("ot\\u{1b}[8mher"), "{screen}");
    assert_no_control_characters(&screen);
}

#[test]
fn the_open_task_draws_no_control_characters() {
    let mut f = hostile_fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 30);
    assert!(screen.contains("notes [2J here"), "{screen}");
    assert!(screen.contains("31mred"), "{screen}");
    assert!(
        screen.matches(DRAWN_TITLE).count() >= 2,
        "in the list and the detail: {screen}"
    );
    assert_no_control_characters(&screen);
}

#[test]
fn views_with_every_project_draw_no_control_characters() {
    let mut f = hostile_fixture();
    // All: tasks of both projects, each with its project's pill.
    f.app.handle_key(key(KeyCode::Char('3')));
    let screen = render(&mut f.app, 127, 30);
    assert!(screen.contains(DRAWN_TITLE), "{screen}");
    assert!(screen.contains("ot\\u{1b}[8mher"), "{screen}");
    assert_no_control_characters(&screen);

    // The move picker lists the projects by name.
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char('m')));
    let screen = render(&mut f.app, 127, 30);
    assert!(screen.contains("ot\\u{1b}[8mher"), "{screen}");
    assert_no_control_characters(&screen);
}

/// Comments, their authors and labels come from any member of a shared project.
#[test]
fn comments_authors_and_labels_draw_no_control_nor_bidi_characters() {
    let mut f = hostile_fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.labels = vec![label("la\u{1b}[8mbel\u{202e}", "ff0000", f.nudo)];
    let mut hostile = comment(
        f.today,
        "body \u{1b}]52;c;eA==\u{7} \u{202e}gnp.exe\u{202c} \u{2066}end\u{9b}2J",
        local_noon(TODAY),
    );
    hostile.author = "au\u{1b}[2Jthor\u{202e}".into();
    task.comments = vec![hostile];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));

    let screen = render(&mut f.app, 127, 40);
    for drawn in [
        "la[8mbel",
        "au[2Jthor",
        "body ]52;c;eA==",
        "gnp.exe",
        "end2J",
    ] {
        assert!(screen.contains(drawn), "{drawn:?} in:\n{screen}");
    }
    assert_no_control_characters(&screen);
    let bidi = screen
        .chars()
        .find(|c| nudo_core::text::is_bidi_control(*c));
    assert_eq!(bidi, None, "{screen}");
}

//! Links between tasks in the detail: the short ids written in a task's notes and comments
//! that name another loaded task are underlined, and the frame keeps where each one is.

use nudo_core::model::short_id;
use ratatui::style::Modifier;

use crate::tui::app::select::Point;

use super::*;

/// Room for the detail beside the list.
const W: u16 = 120;
const H: u16 = 30;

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
    let text = f
        .app
        .frame_map()
        .detail_text
        .as_ref()
        .expect("the detail's text");
    let named: Vec<TaskId> = text.links.iter().map(|link| link.task).collect();
    assert_eq!(named, [f.late, elsewhere_id]);
    for link in &text.links {
        let at = |col| Point { row: link.row, col };
        assert_eq!(text.link_at(at(link.from)), Some(link.task));
        assert_eq!(text.link_at(at(link.to - 1)), Some(link.task));
        assert_eq!(text.link_at(at(link.to)), None);
        let word = text.copy(at(link.from), at(link.to - 1));
        assert_eq!(word, short_id(&link.task));
    }
}

#[test]
fn a_short_id_as_the_address_of_a_markdown_link_is_not_a_task_link() {
    let mut f = fixture();
    let late = short_id(&f.late);
    open_with(&mut f, &format!("See [the blocker]({late})."), "");
    f.screen();
    let text = f.app.frame_map().detail_text.as_ref().unwrap();
    assert_eq!(text.links.len(), 0, "{:?}", text.links);
}

#[test]
fn a_short_id_no_loaded_task_has_is_plain_text() {
    let mut f = fixture();
    open_with(&mut f, "Depends on 0f0f0f.", "And on 1e1e1e.");
    let buffer = drawn(&mut f.app);
    assert!(!underlined(&buffer, "0f0f0f", 0));
    assert!(!underlined(&buffer, "1e1e1e", 0));
    let text = f.app.frame_map().detail_text.as_ref().unwrap();
    assert_eq!(text.links.len(), 0, "{:?}", text.links);
}

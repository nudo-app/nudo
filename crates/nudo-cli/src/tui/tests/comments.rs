//! Adding, editing and deleting comments in the TUI: `C` and the button of the comments
//! open the input of a new one, the arrows and a click highlight one, `e` edits it and `del`
//! deletes it after asking.

use nudo_core::model::{CommentId, TaskPatch};

use crate::client::NewComment;
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::ScrollPanel;
use crate::tui::shared::versions::ServerInfo;

use super::undo::{press_u, run, server, session, status};
use super::*;
use crate::tui::app::drafts::DraftKey;

/// Room for the detail beside the list.
const W: u16 = 127;
const H: u16 = 50;

/// Gives `due today` comments with these bodies, oldest first, and opens it beside the
/// list. Returns their ids.
fn open_with_comments(f: &mut Fixture, bodies: &[&str]) -> Vec<CommentId> {
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments = bodies
        .iter()
        .map(|body| comment(f.today, body, local_noon(TODAY)))
        .collect();
    let ids = task.comments.iter().map(|c| c.id).collect();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    ids
}

/// The input open in the footer is the one of a new comment on `task`.
fn commenting_on(app: &App, task: TaskId) -> bool {
    matches!(app.modal(), Modal::Input(i) if i.kind == InputKind::Comment(task))
}

/// Presses `code` in a detail drawn as the user sees it, and draws it again.
fn press_drawn(app: &mut App, code: KeyCode) -> Option<Effect> {
    render(app, W, H);
    let effect = app.handle_key(key(code));
    render(app, W, H);
    effect
}

#[test]
fn c_in_the_list_opens_the_input_of_a_comment_on_the_selected_task() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('C')));
    assert!(commenting_on(&f.app, f.late), "{:?}", f.app.modal());
    type_text(&mut f.app, "an idea");
    f.app.handle_key(ctrl('j'));
    type_text(&mut f.app, "over two lines");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::AddComment {
            id: f.late,
            author: String::new(),
            body: "an idea\nover two lines".into(),
            reply_to: None,
            ready: false,
            released: false,
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
    // The write succeeded, which drops the draft.
    f.app.drop_draft(DraftKey::Comment(f.late));

    // Nothing typed, or only spaces: it closes and writes nothing.
    f.app.handle_key(key(KeyCode::Char('C')));
    type_text(&mut f.app, "  ");
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn c_in_the_open_task_comments_on_it_or_on_the_highlighted_subtask() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('C')));
    assert!(commenting_on(&f.app, f.today));
    f.app.handle_key(key(KeyCode::Esc));

    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Char('C')));
    assert!(commenting_on(&f.app, f.child));
}

#[test]
fn the_button_of_the_comments_opens_the_same_input() {
    let mut f = fixture();
    open_with_comments(&mut f, &[]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("COMMENTS  0"), "{screen}");
    let (col, row) = spot(&screen, "+ comment");
    assert_eq!(click(&mut f.app, (col + 2, row)), None);
    assert!(commenting_on(&f.app, f.today));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn the_arrows_go_through_the_subtasks_the_add_button_and_the_comments_and_back() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail().item(), Some(DetailItem::CommentButton));
    press_drawn(&mut f.app, KeyCode::Down);
    // The comments are shown oldest first, and the arrows follow.
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[0]));
    assert_eq!(f.app.detail_subtask(), None);
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[1]));
    // Past the last one, it scrolls, and the highlight stays.
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[1]));

    // And back up: the comments, the button, the subtask, then nothing.
    press_drawn(&mut f.app, KeyCode::Up);
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[0]));
    press_drawn(&mut f.app, KeyCode::Up);
    assert_eq!(f.app.detail().item(), Some(DetailItem::CommentButton));
    press_drawn(&mut f.app, KeyCode::Up);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    press_drawn(&mut f.app, KeyCode::Up);
    assert_eq!(f.app.detail().item(), None);

    // Home takes the highlight off a comment too.
    for _ in 0..3 {
        press_drawn(&mut f.app, KeyCode::Down);
    }
    assert!(f.app.detail_comment().is_some());
    press_drawn(&mut f.app, KeyCode::Home);
    assert_eq!(f.app.detail().item(), None);
}

#[test]
fn long_notes_scroll_by_before_a_comment_is_highlighted() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    let ids = open_with_comments(&mut f, &["at the end"]);
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    let mut downs = 0;
    while f.app.detail_comment().is_none() && downs < 60 {
        press_drawn(&mut f.app, KeyCode::Down);
        downs += 1;
    }
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[0]));
    assert!(downs > 10, "the notes scrolled by first: {downs}");
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("at the end"), "in sight: {screen}");

    // Up from the only comment goes to the add button when that is in sight, else takes the
    // highlight off, the subtask being scrolled away.
    press_drawn(&mut f.app, KeyCode::Up);
    assert_eq!(f.app.detail().item(), Some(DetailItem::CommentButton));
    // From there it scrolls up to the subtask, which it highlights again.
    let mut ups = 0;
    while f.app.detail().item() == Some(DetailItem::CommentButton) && ups < 80 {
        press_drawn(&mut f.app, KeyCode::Up);
        ups += 1;
    }
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert!(ups >= 10, "scrolled by first: {ups}");
}

#[test]
fn a_comment_highlighted_below_the_screen_comes_into_sight() {
    let mut f = fixture();
    let long: Vec<String> = (1..=20).map(|i| format!("row {i}")).collect();
    let long = long.join("\n\n");
    let ids = open_with_comments(&mut f, &[&long, "the last one"]);
    render(&mut f.app, W, 20);
    // Through the first comment, which is taller than the screen, one line at a time.
    f.app.handle_key(key(KeyCode::Down));
    let mut downs = 0;
    while f.app.detail_comment().map(|c| c.id) != Some(ids[1]) && downs < 80 {
        render(&mut f.app, W, 20);
        f.app.handle_key(key(KeyCode::Down));
        downs += 1;
    }
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[1]));
    let screen = render(&mut f.app, W, 20);
    assert!(screen.contains("the last one"), "{screen}");
}

#[test]
fn a_click_on_the_body_of_a_tall_comment_does_not_move_the_detail() {
    let mut f = fixture();
    let long: Vec<String> = (1..=40).map(|i| format!("row {i}")).collect();
    let ids = open_with_comments(&mut f, &[&long.join("\n\n")]);
    render(&mut f.app, W, 20);
    for _ in 0..4 {
        press_drawn_at(&mut f.app, KeyCode::PageDown, 20);
    }
    let before = render(&mut f.app, W, 20);
    let scroll = f.app.detail_scroll();
    assert!(scroll > Some(0), "{before}");
    let at = spots(&before, "row ")
        .last()
        .copied()
        .expect("a row in sight");
    click(&mut f.app, at);
    render(&mut f.app, W, 20);
    let after = render(&mut f.app, W, 20);
    assert_eq!(
        f.app.detail_comment().map(|c| c.id),
        Some(ids[0]),
        "{after}"
    );
    assert_eq!(f.app.detail_scroll(), scroll, "{after}");
}

fn press_drawn_at(app: &mut App, code: KeyCode, height: u16) {
    render(app, W, height);
    app.handle_key(key(code));
    render(app, W, height);
}

#[test]
fn a_click_on_a_comment_highlights_it_and_del_deletes_it_after_asking() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    click(&mut f.app, spot(&screen, "second comment"));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[1]));

    // Other keys for a task act on the open task.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, f.today, true))
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    let Modal::Confirm(question) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    assert_eq!(*question.on_yes(), Effect::DeleteComment(ids[1]));
    let screen = render(&mut f.app, W, H);
    assert!(
        screen.contains("Delete comment “second comment”? y/n"),
        "{screen}"
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Effect::DeleteComment(ids[1]))
    );

    // Once the comment is gone, nothing is highlighted, and `del` asks about the task.
    let mut tasks = f.app.data().tasks().to_vec();
    tasks
        .iter_mut()
        .find(|t| t.id == f.today)
        .unwrap()
        .comments
        .pop();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.detail().item(), None);
    assert!(matches!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Effect::AskDeleteTask { id, .. }) if id == f.today
    ));
}

#[test]
fn comments_go_to_the_server_and_u_does_not_take_them_back() {
    let s = server();
    let task = s.add("discuss");
    let notes: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
    let patch = TaskPatch {
        notes_md: Some(notes.join("\n")),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    app.handle_key(key(KeyCode::Right));
    assert!(!render(&mut app, W, 20).contains("+ comment"));

    run(&s, &mut app, |_| Effect::AddComment {
        id: task.id,
        author: String::new(),
        body: "a *thought*".into(),
        reply_to: None,
        ready: false,
        released: false,
    });
    assert_eq!(status(&app), ("Comment added", false));
    let comments = &app.task(task.id).unwrap().comments;
    assert_eq!(comments.len(), 1);
    let id = comments[0].id;
    // The effect's result carries the new comment's id: it is highlighted, and the next
    // frame brings it into sight, at the top of the comments.
    assert_eq!(app.detail().item(), Some(DetailItem::Comment(id)));
    let screen = render(&mut app, W, 20);
    assert!(screen.contains("a thought"), "{screen}");

    press_u(&s, &mut app);
    assert_eq!(status(&app), ("Nothing to undo", false));
    assert_eq!(app.task(task.id).unwrap().comments.len(), 1);

    run(&s, &mut app, |_| Effect::DeleteComment(id));
    assert_eq!(status(&app), ("Comment deleted", false));
    assert_eq!(app.task(task.id).unwrap().comments, []);
}

#[test]
fn a_new_comment_is_highlighted_in_the_task_that_is_open() {
    let mut f = fixture();
    open_with_comments(&mut f, &["first comment"]);
    let new = CommentId::now_v7();
    f.app.highlight_new_comment(f.today, new);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(new)));
    assert!(f.app.detail().reveal(), "the next frame reveals it");

    // Another task is open: nothing changes.
    let mut f = fixture();
    open_with_comments(&mut f, &["first comment"]);
    f.app.highlight_new_comment(f.late, new);
    assert_eq!(f.app.detail().item(), None);
    assert!(!f.app.detail().reveal());

    // None is open.
    let mut f = fixture();
    f.app.highlight_new_comment(f.today, new);
    assert_eq!(f.app.detail().item(), None);
    assert!(!f.app.detail().reveal());
}

#[test]
fn a_new_comment_carries_the_resolved_author() {
    let mut f = fixture();
    f.app.set_author("Diego".into());
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('C')));
    type_text(&mut f.app, "hi");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::AddComment {
            id: f.late,
            author: "Diego".into(),
            body: "hi".into(),
            reply_to: None,
            ready: false,
            released: false,
        })
    );
}

#[test]
fn a_comment_shows_its_author_before_its_date_and_cuts_it_to_fit() {
    let mut f = fixture();
    open_with_comments(&mut f, &["by a person", "by nobody"]);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments[0].author = "Diego".into();
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("Diego \u{b7} "), "{screen}");
    assert_eq!(screen.matches("\u{b7} today 12:00").count(), 1, "{screen}");

    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments[0].author = "a very long author name that cannot fit ".repeat(8);
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, W, H);
    // The author is cut on a line of its own; the date goes under it, whole.
    assert!(!screen.contains("\u{2026} \u{b7} "), "{screen}");
    let cut = screen
        .lines()
        .find(|l| l.contains("a very long author name"))
        .unwrap();
    assert!(cut.contains('\u{2026}'), "{screen}");
    assert_eq!(screen.matches("today 12:00").count(), 2, "{screen}");
}

/// Highlights the comment showing `text` by clicking it, in a detail drawn as the user
/// sees it.
fn highlight_by_click(f: &mut Fixture, text: &str) {
    let screen = render(&mut f.app, W, H);
    click(&mut f.app, spot(&screen, text));
}

#[test]
fn a_click_outside_the_highlighted_comment_takes_the_highlight_off() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "some notes here".into();
    set_tasks(&mut f.app, tasks);
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);

    // On the notes.
    highlight_by_click(&mut f, "first comment");
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[0])));
    let screen = render(&mut f.app, W, H);
    click(&mut f.app, spot(&screen, "some notes here"));
    assert_eq!(f.app.detail().item(), None);

    // On an empty spot of the list, below its rows.
    let open = f.app.detail().task();
    highlight_by_click(&mut f, "first comment");
    assert!(f.app.detail_comment().is_some());
    render(&mut f.app, W, H);
    click(&mut f.app, (40, 20));
    assert_eq!(f.app.detail().item(), None);
    assert_eq!(f.app.detail().task(), open);

    // On an empty spot of the sidebar, which changes neither the view nor the open task.
    highlight_by_click(&mut f, "first comment");
    assert!(f.app.detail_comment().is_some());
    render(&mut f.app, W, H);
    click(&mut f.app, (5, 20));
    assert_eq!(f.app.detail().item(), None);
    assert_eq!(f.app.detail().task(), open);
}

#[test]
fn a_click_on_another_comment_or_on_the_same_one_moves_or_keeps_the_highlight() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);
    highlight_by_click(&mut f, "first comment");
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[0])));
    highlight_by_click(&mut f, "second comment");
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[1])));
    highlight_by_click(&mut f, "second comment");
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[1])));
}

#[test]
fn the_wheel_and_the_scrollbar_keep_the_comment_highlighted() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    let ids = open_with_comments(&mut f, &["at the end"]);
    for _ in 0..60 {
        if f.app.detail_comment().is_some() {
            break;
        }
        press_drawn(&mut f.app, KeyCode::Down);
    }
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[0])));

    let detail = f.app.frame_map().detail().expect("an open task").area;
    let inside = (detail.x + 2, detail.y + 2);
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollUp, inside), Instant::now());
    render(&mut f.app, W, H);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[0])));

    let bar = f
        .app
        .frame_map()
        .scrollbar(ScrollPanel::Detail(f.app.detail().task().unwrap()))
        .expect("a scrollbar");
    click(&mut f.app, (bar.track.x, bar.track.y + 1));
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(ids[0])));
}

/// The input open in the footer is the edit of comment `id`, with this text.
fn editing(app: &App, id: CommentId, text: &str) -> bool {
    matches!(app.modal(), Modal::Input(i)
        if i.kind == InputKind::EditComment(id) && i.field.text() == text)
}

#[test]
fn e_on_a_highlighted_comment_opens_its_body_for_editing() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "line one"]);
    f.app.handle_key(key(KeyCode::Left));
    highlight_by_click(&mut f, "line one");
    assert_eq!(f.app.handle_key(key(KeyCode::Char('e'))), None);
    assert!(editing(&f.app, ids[1], "line one"), "{:?}", f.app.modal());
    // It is multiline: Ctrl+J types a new line, and Enter sends it.
    f.app.handle_key(ctrl('j'));
    type_text(&mut f.app, "line three");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::EditComment {
            id: ids[1],
            body: "line one\nline three".into(),
        })
    );
}

#[test]
fn e_on_a_comment_that_spans_lines_opens_it_in_the_editor() {
    for (body, shown) in [
        ("line one\nline two", "line two"),
        ("dos\r\nlineas", "lineas"),
    ] {
        let mut f = fixture();
        let ids = open_with_comments(&mut f, &["one line", body]);
        f.app.handle_key(key(KeyCode::Left));
        highlight_by_click(&mut f, shown);
        assert_eq!(
            f.app.handle_key(key(KeyCode::Char('e'))),
            Some(Effect::EditInEditor(InEditor::Comment(ids[1])))
        );
        assert!(matches!(f.app.modal(), Modal::None), "{:?}", f.app.modal());
        highlight_by_click(&mut f, "one line");
        assert_eq!(f.app.handle_key(key(KeyCode::Char('e'))), None);
        assert!(editing(&f.app, ids[0], "one line"));
    }
}

/// What `from_editor` makes of the editor leaving `text` in the comment, which has a body
/// of two lines.
fn from_the_editor(text: Option<&str>) -> (Option<Effect>, CommentId) {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["a\nb"]);
    let effect =
        crate::tui::runtime::write::from_editor(&mut f.app, InEditor::Comment(ids[0]), |_, _| {
            Ok(text.map(str::to_owned))
        });
    (effect, ids[0])
}

#[test]
fn a_comment_from_the_editor_loses_its_trailing_newline_and_is_sent_when_it_changed() {
    let (effect, id) = from_the_editor(Some("a\nb\nc\n\n"));
    assert_eq!(
        effect,
        Some(Effect::EditComment {
            id,
            body: "a\nb\nc".into()
        })
    );
}

#[test]
fn an_unchanged_or_blank_comment_from_the_editor_sends_nothing() {
    assert_eq!(from_the_editor(None).0, None);
    assert_eq!(from_the_editor(Some("a\nb\n")).0, None);
    assert_eq!(from_the_editor(Some("a\nb")).0, None);
    assert_eq!(from_the_editor(Some(" \n\n")).0, None);
    assert_eq!(from_the_editor(Some("")).0, None);
}

#[test]
fn the_editor_opens_a_comment_with_its_own_file_and_notice() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["a\nb"]);
    let target =
        crate::tui::runtime::editor::EditorTarget::of(&f.app, InEditor::Comment(ids[0]), "vi")
            .unwrap();
    assert_eq!(target.text, "a\nb");
    assert!(
        target.prefix.starts_with("nudo-") && target.prefix.ends_with("-comment-"),
        "{}",
        target.prefix
    );
    assert!(target.notice.contains("comment"), "{}", target.notice);

    // A comment a reload took away has nothing to open.
    let gone = crate::tui::runtime::editor::EditorTarget::of(
        &f.app,
        InEditor::Comment(CommentId::now_v7()),
        "vi",
    );
    assert!(
        matches!(gone, Err(crate::error::Error::Invalid(why)) if why == "comment not found"),
        "no editor"
    );
}

#[test]
fn e_without_a_highlighted_comment_still_edits_the_title() {
    let mut f = fixture();
    open_with_comments(&mut f, &["a comment"]);
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Title(f.today)));
    f.app.handle_key(key(KeyCode::Esc));

    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Title(f.child)));
}

#[test]
fn an_unchanged_or_blank_edit_sends_nothing() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["a comment"]);
    f.app.handle_key(key(KeyCode::Left));
    highlight_by_click(&mut f, "a comment");
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(editing(&f.app, ids[0], "a comment"));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert!(matches!(f.app.modal(), Modal::None));

    f.app.handle_key(key(KeyCode::Char('e')));
    for _ in 0.."a comment".len() {
        f.app.handle_key(key(KeyCode::Backspace));
    }
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert!(matches!(f.app.modal(), Modal::None));
}

#[test]
fn an_unchanged_indented_body_sends_nothing() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["  - item"]);
    f.app.handle_key(key(KeyCode::Left));
    highlight_by_click(&mut f, "item");
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(editing(&f.app, ids[0], "  - item"), "{:?}", f.app.modal());
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert!(matches!(f.app.modal(), Modal::None));

    // The same in the editor, which adds a newline.
    let sent =
        crate::tui::runtime::write::from_editor(&mut f.app, InEditor::Comment(ids[0]), |_, _| {
            Ok(Some("  - item\n".into()))
        });
    assert_eq!(sent, None);
}

#[test]
fn editing_a_comment_goes_to_the_server() {
    let s = server();
    let task = s.add("discuss");
    let comment = s
        .client
        .add_comment(
            &task.id.to_string(),
            &NewComment::note("Diego", "first draft"),
        )
        .unwrap();
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));

    run(&s, &mut app, |_| Effect::EditComment {
        id: comment.id,
        body: "second draft".into(),
    });
    assert_eq!(status(&app), ("Comment edited", false));
    let comments = &app.task(task.id).unwrap().comments;
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].body_md, "second draft");
    assert_eq!(comments[0].author, "Diego");
    assert_eq!(comments[0].id, comment.id);
}

#[test]
fn a_comment_edited_in_the_editor_goes_to_the_server() {
    let s = server();
    let task = s.add("discuss");
    let comment = s
        .client
        .add_comment(
            &task.id.to_string(),
            &NewComment::note("Diego", "first\ndraft"),
        )
        .unwrap();
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Right));
    app.highlight_item(Some(DetailItem::Comment(comment.id)));
    let effect = app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(
        effect,
        Some(Effect::EditInEditor(InEditor::Comment(comment.id)))
    );

    let mut opened = None;
    crate::tui::apply(&s.client, &mut app, effect.unwrap(), |_, what| {
        opened = Some(what);
        Ok(Some("second\ndraft\n".into()))
    });
    assert_eq!(opened, Some(InEditor::Comment(comment.id)));
    assert_eq!(status(&app), ("Comment edited", false));
    let comments = &app.task(task.id).unwrap().comments;
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].body_md, "second\ndraft");
    assert_eq!(comments[0].author, "Diego");
    assert_eq!(comments[0].id, comment.id);
}

/// Where each `text` is on the screen, as (column, row), top to bottom.
fn spots(screen: &str, text: &str) -> Vec<(u16, u16)> {
    let found = screen.lines().enumerate().filter_map(|(row, line)| {
        let at = line.find(text)?;
        let col = u16::try_from(line[..at].chars().count()).unwrap();
        Some((col, u16::try_from(row).unwrap()))
    });
    found.collect()
}

#[test]
fn enter_on_the_add_button_opens_the_comment_input() {
    let mut f = fixture();
    open_with_comments(&mut f, &["one"]);
    press_drawn(&mut f.app, KeyCode::Down);
    press_drawn(&mut f.app, KeyCode::Down);
    assert_eq!(f.app.detail().item(), Some(DetailItem::CommentButton));
    let screen = render(&mut f.app, W, H);
    // The tab's button is in sight, so the one below the comments is not drawn.
    assert_eq!(spots(&screen, "+ comment").len(), 1, "{screen}");
    assert_eq!(press_drawn(&mut f.app, KeyCode::Enter), None);
    assert!(commenting_on(&f.app, f.today), "{:?}", f.app.modal());
}

#[test]
fn the_add_button_below_the_last_comment_hides_while_the_tabs_is_in_sight() {
    let mut f = fixture();
    // One comment: the tab and the rule that closes the comments are both in sight.
    open_with_comments(&mut f, &["only comment"]);
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("COMMENTS"), "{screen}");
    assert!(screen.contains("only comment"), "{screen}");
    let buttons = spots(&screen, "+ comment");
    let [(_, row)] = buttons[..] else {
        panic!("{buttons:?} in:\n{screen}");
    };
    assert_eq!(row, spot(&screen, "COMMENTS").1, "the tab's: {screen}");
}

#[test]
fn the_add_button_below_the_last_comment_shows_once_the_tabs_is_out_of_sight() {
    let mut f = fixture();
    let bodies: Vec<String> = (1..=20).map(|i| format!("comment {i:02}")).collect();
    let bodies: Vec<&str> = bodies.iter().map(String::as_str).collect();
    open_with_comments(&mut f, &bodies);
    // At the end, the tab is out of sight and the button below the newest comment shows.
    f.app.handle_key(key(KeyCode::End));
    let screen = render(&mut f.app, W, H);
    assert!(
        !screen.contains("COMMENTS"),
        "the tab scrolled away: {screen}"
    );
    let buttons = spots(&screen, "+ comment");
    let [(col, row)] = buttons[..] else {
        panic!("{buttons:?} in:\n{screen}");
    };
    let newest = spot(&screen, "comment 20").1;
    assert!(newest < row, "{screen}");
    assert_eq!(click(&mut f.app, (col + 2, row)), None);
    assert!(commenting_on(&f.app, f.today));
}

/// Reloads the open task with one more comment, as when another client adds it.
fn arrives_from_elsewhere(f: &mut Fixture, body: &str) {
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    let at = local_noon(TODAY) + chrono::Duration::hours(1);
    task.comments.push(comment(f.today, body, at));
    set_tasks(&mut f.app, tasks);
}

fn twenty_comments(f: &mut Fixture) {
    let bodies: Vec<String> = (1..=20).map(|i| format!("comment {i:02}")).collect();
    let bodies: Vec<&str> = bodies.iter().map(String::as_str).collect();
    open_with_comments(f, &bodies);
}

#[test]
fn a_comment_deleted_from_outside_above_the_screen_does_not_move_what_is_read() {
    let mut f = fixture();
    twenty_comments(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, W, H);
    for _ in 0..3 {
        press_drawn(&mut f.app, KeyCode::PageDown);
    }
    let before = render(&mut f.app, W, H);
    assert!(
        !before.contains("COMMENTS"),
        "scrolled past the tab: {before}"
    );
    let row = spot(&before, "comment 05").1;
    let scroll = f.app.detail_scroll();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments.remove(0);
    set_tasks(&mut f.app, tasks);
    let after = render(&mut f.app, W, H);
    assert_eq!(spot(&after, "comment 05").1, row, "{after}");
    assert!(
        f.app.detail_scroll() < scroll,
        "the scroll followed the lines that went"
    );
    assert_eq!(spot(&render(&mut f.app, W, H), "comment 05").1, row);
}

#[test]
fn a_comment_that_arrives_halfway_through_reading_does_not_move_the_scroll() {
    let mut f = fixture();
    twenty_comments(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, W, H);
    for _ in 0..3 {
        press_drawn(&mut f.app, KeyCode::PageDown);
    }
    let before = render(&mut f.app, W, H);
    let row = spot(&before, "comment 05").1;
    let scroll = f.app.detail_scroll();
    arrives_from_elsewhere(&mut f, "arrived");
    let after = render(&mut f.app, W, H);
    assert_eq!(f.app.detail_scroll(), scroll);
    assert_eq!(spot(&after, "comment 05").1, row, "{after}");
    arrives_from_elsewhere(&mut f, "arrived too");
    assert_eq!(f.app.detail_scroll(), scroll);
    assert_eq!(spot(&render(&mut f.app, W, H), "comment 05").1, row);
}

#[test]
fn a_comment_that_arrives_with_the_tab_in_sight_lands_at_the_end_and_nothing_moves() {
    let mut f = fixture();
    twenty_comments(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    let before = render(&mut f.app, W, H);
    assert!(before.contains("COMMENTS"), "{before}");
    let tab = spot(&before, "COMMENTS").1;
    let first = spot(&before, "comment 01").1;
    arrives_from_elsewhere(&mut f, "arrived");
    let after = render(&mut f.app, W, H);
    assert_eq!(f.app.detail_scroll(), Some(0));
    assert_eq!(spot(&after, "COMMENTS").1, tab, "{after}");
    assert_eq!(spot(&after, "comment 01").1, first, "{after}");
}

#[test]
fn a_comment_added_here_is_brought_into_sight_wherever_the_detail_is_scrolled() {
    let mut f = fixture();
    twenty_comments(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, W, H);
    for _ in 0..3 {
        press_drawn(&mut f.app, KeyCode::PageDown);
    }
    let before = f.app.detail_scroll();
    arrives_from_elsewhere(&mut f, "added here");
    let id = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.id == f.today)
        .unwrap();
    let id = id.comments.last().unwrap().id;
    f.app.highlight_new_comment(f.today, id);
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("added here"), "{screen}");
    // It comes in from below, with the minimum scroll: the view moved down to it, and the
    // comment ends in the lower half of the screen.
    let row = screen
        .lines()
        .position(|l| l.contains("added here"))
        .unwrap();
    assert!(row > screen.lines().count() / 2, "row {row}: {screen}");
    assert!(f.app.detail_scroll() > before, "{screen}");
}

#[test]
fn what_the_reader_scrolled_to_since_is_not_moved_by_a_comment_that_arrives() {
    let mut f = fixture();
    twenty_comments(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, W, H);
    press_drawn(&mut f.app, KeyCode::PageDown);
    press_drawn(&mut f.app, KeyCode::PageDown);
    // The reader scrolls and a comment arrives before the next frame: the scroll is theirs.
    f.app.handle_key(key(KeyCode::PageDown));
    let wanted = f.app.detail_scroll();
    arrives_from_elsewhere(&mut f, "arrived");
    render(&mut f.app, W, H);
    assert_eq!(f.app.detail_scroll(), wanted);
}

#[test]
fn no_add_button_below_without_comments() {
    let mut f = fixture();
    open_with_comments(&mut f, &[]);
    let screen = render(&mut f.app, W, H);
    assert_eq!(spots(&screen, "+ comment").len(), 1, "{screen}");
}

#[test]
fn clicking_edit_opens_the_comment_in_the_input() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    let edits = spots(&screen, "✎");
    // Oldest first: the first button is the older comment's.
    assert_eq!(click(&mut f.app, (edits[0].0, edits[0].1)), None);
    assert!(editing(&f.app, ids[0], "first comment"), "{screen}");
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[0]));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn clicking_edit_on_a_multiline_comment_opens_the_editor() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["line one\nline two"]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    let (col, row) = spots(&screen, "✎")[0];
    assert_eq!(
        click(&mut f.app, (col, row)),
        Some(Effect::EditInEditor(InEditor::Comment(ids[0])))
    );
    assert!(matches!(f.app.modal(), Modal::None), "{:?}", f.app.modal());
}

#[test]
fn clicking_delete_asks_first() {
    let mut f = fixture();
    let ids = open_with_comments(&mut f, &["first comment", "second comment"]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    // The header's `✕` that hides completed tasks comes first: skip it.
    let header = &f.app.frame_map().header;
    let (col, row) = spots(&screen, "✕")
        .into_iter()
        .find(|(x, y)| {
            !header
                .iter()
                .any(|(r, _)| r.contains(ratatui::layout::Position::new(*x, *y)))
        })
        .expect("a delete button");
    assert_eq!(click(&mut f.app, (col, row)), None);
    let Modal::Confirm(question) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    // Oldest first: the first button is the older comment's.
    assert_eq!(*question.on_yes(), Effect::DeleteComment(ids[0]));
    assert_eq!(f.app.detail_comment().map(|c| c.id), Some(ids[0]));
}

#[test]
fn a_click_on_a_button_starts_no_text_selection() {
    let mut f = fixture();
    open_with_comments(&mut f, &["first comment"]);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    let (col, row) = spots(&screen, "✎")[0];
    click(&mut f.app, (col, row));
    f.app.handle_key(key(KeyCode::Esc));
    let to = (col + 3, row);
    let now = Instant::now();
    f.app
        .handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), to), now);
    f.app
        .handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), to), now);
    assert_eq!(f.app.take_clipboard(), None);
    assert_eq!(f.app.text_selection(), None);
}

#[test]
fn dragging_over_a_comment_copies_it_without_its_rule() {
    let mut f = fixture();
    open_with_comments(&mut f, &["first comment"]);
    f.app.handle_key(key(KeyCode::Left));
    highlight_by_click(&mut f, "first comment");
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains('╌'), "{screen}");
    let (col, row) = spot(&screen, "first comment");
    let now = Instant::now();
    // From the start of the byline to the end of the body, across the rule.
    let from = (col, row - 2);
    let to = (col + 12, row);
    f.app
        .handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), from), now);
    f.app
        .handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), to), now);
    f.app
        .handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), to), now);
    let copied = f.app.take_clipboard().expect("something copied");
    assert!(copied.contains("first comment"), "{copied:?}");
    assert!(!copied.contains('╌'), "{copied:?}");
}

#[test]
fn the_highlight_scrolls_to_the_add_button() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    open_with_comments(&mut f, &["at the end"]);
    let mut downs = 0;
    while f.app.detail().item() != Some(DetailItem::CommentButton) && downs < 60 {
        press_drawn(&mut f.app, KeyCode::Down);
        downs += 1;
    }
    assert_eq!(f.app.detail().item(), Some(DetailItem::CommentButton));
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("COMMENTS  1"), "in sight: {screen}");
}

#[test]
fn the_highlighted_comment_has_a_faint_background_padding_included_and_keeps_its_styles() {
    use ratatui::style::Modifier;

    let mut f = fixture();
    open_with_comments(&mut f, &["first comment", "second comment"]);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments[0].author = "ana".into();
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Left));
    highlight_by_click(&mut f, "first comment");
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer().clone();
    let screen = buffer_text(&buffer);
    let bg = crate::tui::shared::theme::Theme::default().comment_selected();
    let (col, body) = spot(&screen, "first comment");
    // Padding above the byline, byline, rule, body and padding below.
    let first = body - 3..=body + 1;
    for y in first.clone() {
        // The margin cell on each side too.
        for x in [col - 1, col, col + 5, col + 41] {
            assert_eq!(buffer[(x, y)].bg, bg, "({x}, {y}) in:\n{screen}");
        }
    }
    for y in [body - 4, body + 2, body + 3, body + 4] {
        assert_ne!(
            buffer[(col, y)].bg,
            bg,
            "row {y} is another comment's or nobody's"
        );
    }
    let (col2, second) = spot(&screen, "second comment");
    assert_ne!(buffer[(col2, second)].bg, bg, "the other comment");
    // The byline keeps its bold author, its dim date and its accent buttons.
    let byline = body - 2;
    assert!(
        buffer[(col, byline)].modifier.contains(Modifier::BOLD),
        "{screen}"
    );
    let theme = crate::tui::shared::theme::Theme::default();
    // The newer comment, above, has no author: `spot` finds its date first.
    let date = col + 6; // after "ana · "
    assert_eq!(
        buffer[(date, byline)].fg,
        theme.dim().fg.unwrap(),
        "{screen}"
    );
    let (edit, _) = spot(&screen, "✎");
    assert_eq!(buffer[(edit, byline)].fg, theme.accent());
}

#[test]
fn commenting_on_a_ready_task_asks_the_footer_to_suggest_o() {
    for (stage, ready) in [
        (Some(nudo_core::model::StageId::READY), true),
        (None, false),
    ] {
        let mut f = fixture();
        let mut tasks = f.app.data().tasks().to_vec();
        tasks.iter_mut().find(|t| t.id == f.late).unwrap().stage = stage;
        set_tasks(&mut f.app, tasks);
        select(&mut f.app, f.late);
        f.app.handle_key(key(KeyCode::Char('C')));
        type_text(&mut f.app, "a change of plan");
        assert_eq!(
            f.app.handle_key(key(KeyCode::Enter)),
            Some(Effect::AddComment {
                id: f.late,
                author: String::new(),
                body: "a change of plan".into(),
                reply_to: None,
                ready,
                released: false,
            }),
            "{stage:?}"
        );
    }
}

#[test]
fn a_comment_of_someone_else_is_offered_only_what_its_role_allows() {
    use nudo_core::model::Role;
    use uuid::Uuid;

    let (me, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
    // The author, the role, and whether `e` and `del` do something.
    for (author, role, edits, deletes) in [
        (me, Role::Editor, true, true),
        (other, Role::Editor, false, false),
        (other, Role::Owner, false, true),
    ] {
        let mut f = fixture();
        open_with_comments(&mut f, &["one"]);
        let mut tasks = f.app.data().tasks().to_vec();
        for comment in tasks.iter_mut().flat_map(|t| &mut t.comments) {
            comment.created_by = Some(author);
        }
        set_tasks(&mut f.app, tasks);
        let project = f.app.task(f.today).unwrap().project_id;
        set_role(&mut f.app, project, role);
        f.app.set_live(Live::Connected);
        f.app.server_answered(Some(ServerInfo {
            api: 1,
            version: "0.0.0".into(),
            user: Some(me),
        }));
        let id = f.app.task(f.today).unwrap().comments[0].id;
        let highlight = |app: &mut App| app.highlight_clicked(DetailItem::Comment(id));
        highlight(&mut f.app);
        let screen = render(&mut f.app, W, H);
        let byline = screen.lines().find(|line| line.contains('↩')).unwrap();
        assert_eq!(byline.contains('✎'), edits, "{byline}");
        assert_eq!(byline.contains('✕'), deletes, "{byline}");
        f.app.handle_key(key(KeyCode::Char('e')));
        assert_eq!(!matches!(f.app.modal(), Modal::None), edits);
        if edits {
            f.app.handle_key(key(KeyCode::Esc));
        }
        highlight(&mut f.app);
        f.app.handle_key(key(KeyCode::Delete));
        assert_eq!(!matches!(f.app.modal(), Modal::None), deletes);
    }
}

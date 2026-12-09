//! Replies and questions in the detail (ADR 0103): how they are drawn, a click on an
//! option's button, a digit asking before it answers, `R` opening a reply, and the refusal
//! of the server when a task with open questions is taken out of `needs-input`.

use nudo_core::model::{Comment, CommentId, CommentKind, Stage, TaskId};

use super::screens::{assert_screen, standard};
use super::undo::{run, server, session, status};
use super::*;
use crate::client::NewComment;
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::DetailButton;

fn id(n: u128) -> CommentId {
    CommentId::from_uuid(Uuid::from_u128(0xabc0_0000 + n))
}

/// The ids of the three questions of [`asking`], and of the reply that answers the second.
const SHIP: u128 = 1;
const COLOR: u128 = 2;
const COLOR_ANSWER: u128 = 3;
const NEVER_MIND: u128 = 4;

fn written(task: TaskId, n: u128, body: &str, author: &str) -> Comment {
    Comment {
        id: id(n),
        author: author.into(),
        ..comment(task, body, local_noon(TODAY))
    }
}

fn question(task: TaskId, n: u128, body: &str, options: &[&str]) -> Comment {
    Comment {
        kind: CommentKind::Question,
        options: options.iter().map(|o| (*o).to_string()).collect(),
        ..written(task, n, body, "Agent")
    }
}

/// `due today` open beside the list with an open question that has options, a question with
/// options that Diego answered with one of them, and a withdrawn one, with fixed ids.
fn asking(width: u16, height: u16) -> Fixture {
    let mut f = standard(width, height);
    let mut tasks = f.app.data().tasks().to_vec();
    let today = f.today;
    let task = tasks.iter_mut().find(|t| t.id == today).unwrap();
    let mut answer = written(today, COLOR_ANSWER, "Blue", "Diego");
    answer.reply_to = Some(id(COLOR));
    let mut withdrawn = question(today, NEVER_MIND, "Never mind?", &[]);
    withdrawn.withdrawn_at = Some(local_noon(TODAY));
    task.comments = vec![
        question(today, SHIP, "Ship it today?", &["Yes", "No"]),
        question(today, COLOR, "Which color?", &["Red", "Blue"]),
        answer,
        withdrawn,
    ];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, today);
    f.press(KeyCode::Right);
    f
}

/// Highlights the comment `n` with the arrows, drawing between presses as the user sees it.
fn highlight(f: &mut Fixture, n: u128) {
    for _ in 0..80 {
        f.screen();
        if f.app.detail().item() == Some(DetailItem::Comment(id(n))) {
            return;
        }
        f.press(KeyCode::Down);
    }
    panic!("comment {n} never highlighted");
}

#[test]
fn the_detail_shows_the_questions_and_their_replies() {
    let mut f = asking(127, 64);
    assert_screen(
        "detail_with_questions",
        "`due today` with an open question, one answered by a reply and a withdrawn one, and the notice of its open question",
        &mut f,
    );
}

#[test]
fn the_notice_counts_the_open_questions_and_goes_when_none_is_left() {
    let mut f = asking(127, 64);
    assert!(f.screen().contains("1 unanswered question"));
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments.truncate(2);
    task.comments[1].reply_to = None;
    set_tasks(&mut f.app, tasks);
    assert!(f.screen().contains("2 unanswered questions"));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().comments = Vec::new();
    set_tasks(&mut f.app, tasks);
    assert!(!f.screen().contains("unanswered"));
}

#[test]
fn a_click_on_an_option_answers_the_question_with_it() {
    let mut f = asking(127, 64);
    f.screen();
    let buttons = f.app.frame_map().detail_buttons.clone();
    let (rect, kind) = buttons
        .iter()
        .find(|(_, kind)| matches!(kind, DetailButton::Answer { option: 1, .. }))
        .copied()
        .expect("the button of the second option");
    assert_eq!(
        kind,
        DetailButton::Answer {
            question: id(SHIP),
            option: 1
        }
    );
    assert_eq!(
        click(&mut f.app, (rect.x, rect.y)),
        Some(Effect::AddComment {
            id: f.today,
            author: f.app.author().to_string(),
            body: "No".into(),
            reply_to: Some(id(SHIP)),
            ready: false,
        })
    );
    // The answered question's options are not buttons any more, nor the withdrawn one's.
    assert_eq!(
        buttons
            .iter()
            .filter(|(_, k)| matches!(k, DetailButton::Answer { .. }))
            .count(),
        2
    );
}

#[test]
fn a_digit_asks_before_answering_the_highlighted_question() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    let view = f.app.list().view();
    assert_eq!(f.press(KeyCode::Char('2')), None);
    let Modal::Confirm(question) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    let answer = Effect::AddComment {
        id: f.today,
        author: f.app.author().to_string(),
        body: "No".into(),
        reply_to: Some(id(SHIP)),
        ready: false,
    };
    assert_eq!(*question.on_yes(), answer);
    let screen = f.screen();
    assert!(screen.contains("Answer “No” to c00001? y/n"), "{screen}");
    assert_eq!(f.press(KeyCode::Char('y')), Some(answer));
    assert_eq!(f.app.list().view(), view, "the view did not change");
}

#[test]
fn a_digit_without_an_open_question_with_that_option_still_switches_views() {
    let mut f = asking(127, 64);
    // The question has two options: `3` is the third view.
    highlight(&mut f, SHIP);
    assert_eq!(f.press(KeyCode::Char('3')), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::All);

    // An answered question and a withdrawn one are not asked about.
    for n in [COLOR, NEVER_MIND] {
        let mut f = asking(127, 64);
        highlight(&mut f, n);
        f.press(KeyCode::Char('2'));
        assert_eq!(*f.app.modal(), Modal::None, "comment {n}");
        assert_eq!(f.app.list().view(), View::Upcoming, "comment {n}");
    }

    // With no comment highlighted, either.
    let mut f = asking(127, 64);
    f.screen();
    f.press(KeyCode::Char('1'));
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Today);
}

#[test]
fn r_opens_the_reply_to_the_highlighted_comment_and_sends_it() {
    let mut f = asking(127, 64);
    highlight(&mut f, NEVER_MIND);
    assert_eq!(f.press(KeyCode::Char('R')), None);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Reply(id(NEVER_MIND))));
    let screen = f.screen();
    assert!(screen.contains("Reply"), "{screen}");
    type_text(&mut f.app, "fine");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::AddComment {
            id: f.today,
            author: f.app.author().to_string(),
            body: "fine".into(),
            reply_to: Some(id(NEVER_MIND)),
            ready: false,
        })
    );
}

#[test]
fn a_reply_that_is_given_up_comes_back_as_a_draft() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    f.press(KeyCode::Char('R'));
    type_text(&mut f.app, "let me think");
    f.press(KeyCode::Esc);
    assert!(f.app.has_draft(DraftKey::Reply(id(SHIP))));
    assert!(!f.app.has_draft(DraftKey::Comment(f.today)));
    f.press(KeyCode::Char('R'));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "let me think"));
}

#[test]
fn r_with_nothing_highlighted_does_nothing() {
    let mut f = asking(127, 64);
    f.screen();
    assert_eq!(f.press(KeyCode::Char('R')), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_task_with_an_open_question_shows_its_mark_in_the_list() {
    let mut f = asking(127, 64);
    let screen = f.screen();
    // The list is the middle panel.
    let row = (screen.lines())
        .map(|l| l.chars().skip(30).take(50).collect::<String>())
        .find(|l| l.contains("due today"))
        .expect("the task in the list");
    assert!(row.contains(crate::marks::QUESTIONS), "{row}");
}

#[test]
fn answering_through_the_server_closes_the_question_and_the_notice() {
    let s = server();
    let task = s.add("decide");
    let ask = s
        .client
        .add_comment(
            &task.id.to_string(),
            &NewComment {
                question: true,
                options: &["Yes".to_string(), "No".to_string()],
                ..NewComment::note("Agent", "Ship it?")
            },
        )
        .unwrap();
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, task.id);
    app.handle_key(key(KeyCode::Right));
    assert!(render(&mut app, 127, 40).contains("1 unanswered question"));

    run(&s, &mut app, |app| Effect::AddComment {
        id: task.id,
        author: app.author().to_string(),
        body: "Yes".into(),
        reply_to: Some(ask.id),
        ready: false,
    });
    let held = app.task(task.id).unwrap();
    assert_eq!(held.open_questions().len(), 0);
    let reply = held.comments.iter().find(|c| c.reply_to == Some(ask.id));
    assert_eq!(reply.map(|c| c.body_md.as_str()), Some("Yes"));
    assert!(!render(&mut app, 127, 40).contains("unanswered"));
}

#[test]
fn taking_a_task_out_of_needs_input_names_its_open_questions() {
    let s = server();
    let task = s.add("decide");
    let ask = s
        .client
        .add_comment(
            &task.id.to_string(),
            &NewComment {
                question: true,
                ..NewComment::note("Agent", "Ship it?")
            },
        )
        .unwrap();
    let mut app = session(&s);
    run(&s, &mut app, |_| Effect::SetStage {
        id: task.id,
        stage: Some(Stage::Wip),
        issue: None,
    });
    let (text, error) = status(&app);
    assert!(error);
    assert!(text.contains("open questions"), "{text}");
    assert!(text.contains(&ask.short_id()), "{text}");
}

mod es {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "es");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn the_detail_shows_the_questions_in_spanish() {
        speak("es");
        let mut f = asking(127, 64);
        assert_screen(
            "es_detail_with_questions",
            "`due today` with its questions and the notice in Spanish",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn answering_asks_in_spanish() {
        speak("es");
        let mut f = asking(127, 64);
        highlight(&mut f, SHIP);
        f.press(KeyCode::Char('1'));
        let screen = f.screen();
        assert!(
            screen.contains("¿Responder “Yes” a c00001? y/n"),
            "{screen}"
        );
    }
}

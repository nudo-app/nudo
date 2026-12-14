//! Replies and questions in the detail (ADR 0103): how they are drawn, a click on an
//! option's button or its digit picking it and the send button answering, `R` opening a
//! reply, and the refusal of the server when a task with open questions is taken out of
//! `needs-input`.

use nudo_core::model::{Comment, CommentId, CommentKind, StageDef, StageId, TaskId};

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

/// The answer to `SHIP` with its option `No`.
fn no_to_ship(f: &Fixture) -> Effect {
    Effect::AddComment {
        id: f.today,
        author: f.app.author().to_string(),
        body: "No".into(),
        reply_to: Some(id(SHIP)),
        ready: false,
        released: false,
    }
}

#[test]
fn an_answer_that_closes_the_last_question_of_a_needs_input_task_says_it_goes_back_to_open() {
    let answer_ship = |f: &mut Fixture| {
        highlight(f, SHIP);
        f.press(KeyCode::Char('2'));
        f.press(KeyCode::Enter).expect("an answer")
    };
    let released = |effect: Effect| matches!(effect, Effect::AddComment { released: true, .. });

    // Another question is open: the answer does not release the task.
    let mut f = asking(127, 64);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.stage = Some(StageId::NEEDS_INPUT);
    task.comments[2].reply_to = None;
    set_tasks(&mut f.app, tasks);
    assert!(!released(answer_ship(&mut f)));

    // Only `SHIP` is open.
    let mut f = asking(127, 64);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.stage = Some(StageId::NEEDS_INPUT);
    set_tasks(&mut f.app, tasks);
    assert!(released(answer_ship(&mut f)));
}

/// Where the last frame drew the detail button `which`.
fn button_at(f: &Fixture, which: impl Fn(&DetailButton) -> bool) -> Option<(u16, u16)> {
    (f.app.frame_map().detail.as_ref().unwrap().buttons.iter())
        .find(|(_, kind)| which(kind))
        .map(|(rect, _)| (rect.x, rect.y))
}

#[test]
fn a_click_on_an_option_picks_it_and_only_the_send_button_answers() {
    let mut f = asking(127, 64);
    f.screen();
    // The answered question's options are not buttons any more, nor the withdrawn one's.
    let answers = (f.app.frame_map().detail.as_ref().unwrap().buttons.iter())
        .filter(|(_, k)| matches!(k, DetailButton::Answer { .. }))
        .count();
    assert_eq!(answers, 2);
    assert_eq!(
        button_at(&f, |k| matches!(k, DetailButton::SendAnswer(_))),
        None
    );
    let second = |k: &DetailButton| {
        *k == DetailButton::Answer {
            question: id(SHIP),
            option: 1,
        }
    };
    let at = button_at(&f, second).expect("the button of the second option");
    assert_eq!(click(&mut f.app, at), None, "nothing is written yet");
    assert_eq!(f.app.detail().picked(), Some((id(SHIP), 1)));
    let screen = f.screen();
    assert!(screen.contains("[X] 2 No"), "{screen}");
    let send = button_at(&f, |k| *k == DetailButton::SendAnswer(id(SHIP))).expect("send");
    assert_eq!(click(&mut f.app, send), Some(no_to_ship(&f)));
    assert_eq!(f.app.detail().picked(), None, "sent, the pick goes");
}

/// `due today` open with one question of many lines and two options, in a short panel.
fn asking_at_length() -> Fixture {
    let mut f = standard(127, 20);
    let mut tasks = f.app.data().tasks().to_vec();
    let today = f.today;
    let body: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
    let task = tasks.iter_mut().find(|t| t.id == today).unwrap();
    task.comments = vec![question(today, SHIP, &body.join("\n\n"), &["Yes", "No"])];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, today);
    f.press(KeyCode::Right);
    f.screen();
    for _ in 0..40 {
        if button_at(&f, |k| matches!(k, DetailButton::Answer { .. })).is_some() {
            break;
        }
        f.press(KeyCode::PageDown);
        f.screen();
    }
    f
}

#[test]
fn a_click_on_an_option_of_a_question_taller_than_the_detail_keeps_the_scroll() {
    let mut f = asking_at_length();
    let scroll = f.app.detail_scroll();
    assert!(scroll > Some(0), "scrolled down to the options");
    let second = |k: &DetailButton| matches!(k, DetailButton::Answer { option: 1, .. });
    let at = button_at(&f, second).expect("the button of the second option");
    click(&mut f.app, at);
    let screen = f.screen();
    assert_eq!(f.app.detail_scroll(), scroll, "{screen}");
    assert!(screen.contains("[X] 2 No"), "{screen}");
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(id(SHIP))));
}

#[test]
fn a_click_on_the_send_button_of_a_tall_question_keeps_the_scroll() {
    let mut f = asking_at_length();
    let first = |k: &DetailButton| matches!(k, DetailButton::Answer { option: 0, .. });
    let at = button_at(&f, first).expect("the first option");
    click(&mut f.app, at);
    f.screen();
    let is_send = |k: &DetailButton| *k == DetailButton::SendAnswer(id(SHIP));
    for _ in 0..5 {
        if button_at(&f, is_send).is_some() {
            break;
        }
        f.press(KeyCode::PageDown);
        f.screen();
    }
    let scroll = f.app.detail_scroll();
    let send = button_at(&f, is_send).expect("send");
    click(&mut f.app, send);
    let screen = f.screen();
    // The send button goes with the pick and the detail ends a line or two sooner, so the
    // scroll may settle there, but it does not go back to the header of the question.
    let after = f.app.detail_scroll().unwrap();
    assert!(
        (scroll.unwrap() - 3..=scroll.unwrap()).contains(&after),
        "{screen}"
    );
}

#[test]
fn a_second_click_on_the_picked_option_takes_the_pick_off() {
    let mut f = asking(127, 64);
    f.screen();
    let first = |k: &DetailButton| {
        *k == DetailButton::Answer {
            question: id(SHIP),
            option: 0,
        }
    };
    let at = button_at(&f, first).expect("the button of the first option");
    click(&mut f.app, at);
    assert_eq!(f.app.detail().picked(), Some((id(SHIP), 0)));
    f.screen();
    click(&mut f.app, at);
    assert_eq!(f.app.detail().picked(), None);
    assert!(!f.screen().contains("Send"));
}

#[test]
fn a_digit_picks_the_option_and_enter_sends_it() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    let view = f.app.list().view();
    assert_eq!(f.press(KeyCode::Char('2')), None);
    assert_eq!(*f.app.modal(), Modal::None, "it asks nothing");
    assert_eq!(f.app.detail().picked(), Some((id(SHIP), 1)));
    assert_eq!(f.press(KeyCode::Enter), Some(no_to_ship(&f)));
    assert_eq!(f.app.detail().picked(), None);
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
        assert_eq!(f.app.detail().picked(), None, "comment {n}");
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
fn the_reply_button_at_the_right_of_a_byline_opens_the_reply_to_its_comment() {
    let mut f = asking(127, 64);
    f.screen();
    let reply = |k: &DetailButton| *k == DetailButton::Reply(id(COLOR));
    let at = button_at(&f, reply).expect("the reply button of the second question");
    assert_eq!(click(&mut f.app, at), None);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Comment(id(COLOR))));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Reply(id(COLOR))));
}

#[test]
fn r_opens_the_reply_to_the_highlighted_comment_and_sends_it() {
    let mut f = asking(127, 64);
    highlight(&mut f, NEVER_MIND);
    assert_eq!(f.press(KeyCode::Char('r')), None);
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
            released: false,
        })
    );
}

#[test]
fn a_highlighted_comment_offers_only_its_keys() {
    let mut f = asking(127, 64);
    highlight(&mut f, NEVER_MIND);
    let hints: Vec<String> = crate::tui::view::hints::footer_hints(f.app.hint_context())
        .into_iter()
        .map(|(key, what)| format!("{key} {what}"))
        .collect();
    assert_eq!(hints[1..], ["e edit", "r reply", "del delete"]);
}

#[test]
fn a_reply_that_is_given_up_comes_back_as_a_draft() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    f.press(KeyCode::Char('r'));
    type_text(&mut f.app, "let me think");
    f.press(KeyCode::Esc);
    assert!(f.app.has_draft(DraftKey::Reply(id(SHIP))));
    assert!(!f.app.has_draft(DraftKey::Comment(f.today)));
    f.press(KeyCode::Char('r'));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "let me think"));
}

#[test]
fn r_with_nothing_highlighted_does_nothing() {
    let mut f = asking(127, 64);
    f.screen();
    assert_eq!(f.press(KeyCode::Char('r')), None);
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
        released: false,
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
    let stages = [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat();
    let set = nudo_core::api::SetStages {
        stages,
        moves: std::collections::BTreeMap::new(),
    };
    s.client.set_stages(s.project.id, &set).unwrap();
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
        stage: Some(StageId::IN_PROGRESS),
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
    fn the_send_button_is_in_spanish() {
        speak("es");
        let mut f = asking(127, 64);
        highlight(&mut f, SHIP);
        f.press(KeyCode::Char('1'));
        let screen = f.screen();
        assert!(screen.contains(" Enviar "), "{screen}");
    }
}

#[test]
fn the_enter_and_the_send_button_that_answer_wait_like_any_other_write() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    let enter = KeyEvent::from(KeyCode::Enter);
    assert!(
        !f.app.key_may_write(enter),
        "nothing picked: it writes nothing"
    );
    f.press(KeyCode::Char('2'));
    assert!(f.app.key_may_write(enter));
    f.screen();
    let down = |at| mouse(MouseEventKind::Down(MouseButton::Left), at);
    let send = button_at(&f, |k| *k == DetailButton::SendAnswer(id(SHIP))).expect("send");
    assert!(f.app.mouse_may_write(down(send)));
    let option = |k: &DetailButton| {
        *k == DetailButton::Answer {
            question: id(SHIP),
            option: 0,
        }
    };
    let option = button_at(&f, option).expect("an option");
    assert!(!f.app.mouse_may_write(down(option)), "an option only picks");
}

#[test]
fn a_pick_is_forgotten_once_its_question_is_answered_elsewhere() {
    let mut f = asking(127, 64);
    highlight(&mut f, SHIP);
    f.press(KeyCode::Char('2'));
    assert!(f.app.detail().picked().is_some());
    let mut tasks = f.app.data().tasks().to_vec();
    let today = f.today;
    let mut answer = written(today, 9, "Yes", "Diego");
    answer.reply_to = Some(id(SHIP));
    tasks
        .iter_mut()
        .find(|t| t.id == today)
        .unwrap()
        .comments
        .push(answer);
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.detail().picked(), None);
}

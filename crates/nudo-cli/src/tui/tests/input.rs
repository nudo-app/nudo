use nudo_core::model::MAX_TITLE_CHARS;

use super::*;
use crate::tui::app::drafts::DraftKey;

#[test]
fn adding_a_task_and_a_subtask() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "Write tests");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::Add {
            project: Some(f.nudo),
            parent: None,
            title: "Write tests".into(),
            due: None,
            labels: Vec::new(),
        })
    );
    // The input stays open until the task is saved.
    assert!(matches!(f.app.modal(), Modal::Input(input) if input.field.text() == "Write tests"));
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(*f.app.modal(), Modal::None);

    // In an open subtask, a adds to its parent (one level only).
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "x");
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Effect::Add { parent, .. }) => assert_eq!(parent, Some(f.today)),
        other => panic!("unexpected {other:?}"),
    }
    f.app.handle_key(key(KeyCode::Esc));

    // Adding from Today dates the task today.
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    match f.app.modal() {
        Modal::Input(input) => {
            assert!(matches!(
                input.kind,
                InputKind::Add {
                    due_today: true,
                    ..
                }
            ));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn input_editing_and_cancel() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('e')));
    // Prefilled with the title; ctrl-u clears it.
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "Revisar ñandú");
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Backspace));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::SetTitle(f.later, "Revisar ñanú".into()))
    );

    // Esc cancels without an effect; empty titles are ignored.
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
}

#[test]
fn input_readline_bindings() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "uno ñandú  tres");
    // Ctrl-W deletes the word before the cursor, keeping the spaces before it.
    f.app.handle_key(ctrl('w'));
    f.app.handle_key(ctrl('w'));
    f.app.handle_key(ctrl('a'));
    type_text(&mut f.app, "X");
    f.app.handle_key(ctrl('e'));
    type_text(&mut f.app, "dos ab");
    // Ctrl-K deletes from the cursor to the end.
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(ctrl('k'));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::SetTitle(f.later, "Xuno dos".into()))
    );

    // While searching, Ctrl-W updates the live filter.
    f.app.handle_key(key(KeyCode::Char('/')));
    type_text(&mut f.app, "uno dos");
    f.app.handle_key(ctrl('w'));
    assert_eq!(f.app.search().filter(), "uno ");
}

#[test]
fn input_ignores_ctrl_and_alt_chars() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "ab");
    f.app.handle_key(ctrl('b'));
    f.app.handle_key(alt('x'));
    f.app.handle_key(ctrl('z'));
    // AltGr chars arrive as Ctrl+Alt on Windows and are typed.
    f.app.handle_key(KeyEvent::new(
        KeyCode::Char('@'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    ));
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Effect::Add { title, .. }) => assert_eq!(title, "ab@"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn due_dates_and_delete_confirmation() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('d')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "viernes");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::set_due_at(
            &f.app,
            f.late,
            Some(day("2026-10-23")),
            None
        ))
    );

    // Deleting asks first, once the subtasks are counted on the server.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Effect::AskDeleteTask {
            id: f.late,
            title: "late one".into()
        })
    );
    // The key labelled "delete" on a Mac keyboard sends Backspace.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Backspace)),
        Some(Effect::AskDeleteTask {
            id: f.late,
            title: "late one".into()
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

/// The last `rows` lines of the screen.
fn tail(screen: &str, rows: usize) -> Vec<&str> {
    let lines = without_band_end(screen);
    lines[lines.len() - rows..].to_vec()
}

/// Where the text cursor is drawn.
fn cursor(app: &mut App, width: u16, height: u16) -> (u16, u16) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, app);
    let position = terminal.get_cursor_position().unwrap();
    (position.x, position.y)
}

#[test]
fn long_input_wraps_and_the_cursor_follows() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "configure access to the api");
    assert_eq!(
        tail(&render(&mut f.app, 30, 10), 2),
        [
            format!(" New task (27/{MAX_TITLE_CHARS}): configure").as_str(),
            " access to the api"
        ]
    );
    assert_eq!(cursor(&mut f.app, 30, 10), (18, 8));
    f.app.handle_key(key(KeyCode::Home));
    assert_eq!(cursor(&mut f.app, 30, 10), (20, 7));
}

#[test]
fn up_and_down_move_by_the_rows_of_a_wrapped_title() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "configure access to the api");
    assert_eq!(cursor(&mut f.app, 30, 10), (18, 8));
    // No position on the first row is as far left as the cursor: it goes to the first.
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(cursor(&mut f.app, 30, 10), (20, 7));
    // From the first row, it goes to the start of the text, which is there already.
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(cursor(&mut f.app, 30, 10), (20, 7));
    // The column it started from is kept.
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(cursor(&mut f.app, 30, 10), (18, 8));
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        cursor(&mut f.app, 30, 10),
        (18, 8),
        "the last row goes to the end"
    );
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Effect::Add { title, .. }) => assert_eq!(title, "configure access to the api"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_list_gives_up_rows_to_a_long_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, &"word ".repeat(30));
    let screen = render(&mut f.app, 30, 12);
    // The tallest footer for this screen: a third of it.
    assert_eq!(footer_rows(&screen), 4, "{screen}");
    assert!(screen.contains("late one"), "{screen}");
}

/// Rows of input at the bottom of the screen, once the text fills the footer.
fn footer_rows(screen: &str) -> usize {
    without_band_end(screen)
        .iter()
        .rev()
        .take_while(|l| l.contains("word"))
        .count()
}

#[test]
fn input_past_the_tallest_footer_scrolls_rows_with_the_cursor() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let text: String = (0..40).map(|i| format!("w{i:02} ")).collect();
    type_text(&mut f.app, text.trim_end());
    // The end stays in view, with the hidden start marked.
    let screen = render(&mut f.app, 24, 9);
    assert!(tail(&screen, 3)[0].starts_with('…'), "{screen}");
    assert!(
        without_band_end(&screen).last().unwrap().ends_with("w39"),
        "{screen}"
    );
    let (_, bottom) = cursor(&mut f.app, 24, 9);
    assert_eq!(bottom, 7);
    // Moving up does not scroll until the cursor reaches the top row.
    let end = render(&mut f.app, 24, 9);
    while cursor(&mut f.app, 24, 9).1 > 5 {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(render(&mut f.app, 24, 9), end);
    while render(&mut f.app, 24, 9) == end {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(cursor(&mut f.app, 24, 9).1, 5);
    f.app.handle_key(key(KeyCode::Home));
    let screen = render(&mut f.app, 24, 9);
    assert!(tail(&screen, 3)[0].starts_with(" New task"), "{screen}");
    assert!(tail(&screen, 3)[2].starts_with('…'), "{screen}");
    assert_eq!(cursor(&mut f.app, 24, 9), (21, 5));
}

#[test]
fn delete_confirmation_wraps_the_whole_title() {
    let mut f = fixture();
    f.app.ask(asking_project(
        f.nudo,
        "Configure access to the API of X",
        1,
        0,
    ));
    assert_eq!(
        tail(&render(&mut f.app, 30, 12), 3),
        [
            " Delete project “Configure",
            " access to the API of X” and",
            " its 1 task (1 open)? y/n",
        ]
    );
}

#[test]
fn delete_confirmation_shortens_a_huge_title_but_not_the_keys() {
    let mut f = fixture();
    let name = "very long title ".repeat(50);
    f.app.ask(asking_project(f.nudo, &name, 1, 0));
    let screen = render(&mut f.app, 30, 30);
    let footer = tail(&screen, 5).join("\n");
    assert!(footer.starts_with(" Delete project “very"), "{screen}");
    assert!(footer.contains('…'), "{screen}");
    assert!(footer.ends_with("y/n"), "{screen}");

    // Too narrow for anything else, the answer is what stays.
    let screen = render(&mut f.app, 20, 5);
    assert_eq!(
        without_band_end(&screen).last(),
        Some(&" open)? y/n"),
        "{screen}"
    );
}

#[test]
fn long_status_wraps_and_is_cut_only_past_the_tallest_footer() {
    let mut f = fixture();
    f.app.set_status("could not reach the server at home", true);
    assert_eq!(
        tail(&render(&mut f.app, 20, 12), 2),
        [" could not reach", " the server at home"]
    );
    f.app.set_status("failure ".repeat(40), true);
    let screen = render(&mut f.app, 20, 12);
    assert_eq!(tail(&screen, 4)[3], " failure failure…", "{screen}");

    // On a full row, the `…` takes the last column before the free one.
    f.app.set_status("abcdefgh ".repeat(40), true);
    let screen = render(&mut f.app, 10, 12);
    assert_eq!(tail(&screen, 4)[3], " abcdefg…", "{screen}");
}

fn input_text(app: &App) -> &str {
    match app.modal() {
        Modal::Input(input) => input.field.text(),
        modal => panic!("not in an input: {modal:?}"),
    }
}

#[test]
fn j_and_k_are_text_in_every_input() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let selected = f.app.list().selected();
    for open in ['a', 'e', 'd', 'n'] {
        f.app.handle_key(key(KeyCode::Char(open)));
        assert!(matches!(f.app.modal(), Modal::Input(_)), "{open}");
        let before = input_text(&f.app).to_string();
        type_text(&mut f.app, "jk");
        assert_eq!(input_text(&f.app), format!("{before}jk"), "{open}");
        assert_eq!(f.app.list().selected(), selected, "{open}");
        f.app.handle_key(key(KeyCode::Esc));
    }

    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "jk");
    assert_eq!(f.app.search().filter(), "jk");
}

#[test]
fn title_inputs_count_as_you_type() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(
        render(&mut f.app, 60, 12).contains(&format!("New task  nudo  (0/{MAX_TITLE_CHARS}):"))
    );
    type_text(&mut f.app, "añb");
    assert!(
        render(&mut f.app, 60, 12).contains(&format!("New task  nudo  (3/{MAX_TITLE_CHARS}): añb"))
    );
    f.app.handle_paste("cd");
    assert!(
        render(&mut f.app, 60, 12)
            .contains(&format!("New task  nudo  (5/{MAX_TITLE_CHARS}): añbcd"))
    );
    f.app.handle_key(key(KeyCode::Esc));

    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(render(&mut f.app, 60, 12).contains(&format!("Title (8/{MAX_TITLE_CHARS}): late one")));
    f.app.handle_key(key(KeyCode::Esc));

    // Other inputs have no limit to count against.
    f.app.handle_key(key(KeyCode::Char('s')));
    assert!(!render(&mut f.app, 60, 12).contains(&format!("/{MAX_TITLE_CHARS}")));
}

#[test]
fn typing_stops_at_the_title_limit() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let longest = "a".repeat(MAX_TITLE_CHARS);
    type_text(&mut f.app, &longest);
    type_text(&mut f.app, "b");
    // Also with the cursor in the middle, and deleting makes room again.
    f.app.handle_key(key(KeyCode::Home));
    type_text(&mut f.app, "b");
    assert_eq!(input_text(&f.app), longest);
    f.app.handle_key(key(KeyCode::Delete));
    type_text(&mut f.app, "b");
    assert_eq!(input_text(&f.app).chars().next(), Some('b'));
    assert!(matches!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::Add { .. })
    ));
}

#[test]
fn a_paste_is_cut_to_the_title_limit() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "ab");
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_paste(&"ñ".repeat(MAX_TITLE_CHARS));
    let expected = format!("a{}b", "ñ".repeat(MAX_TITLE_CHARS - 2));
    assert_eq!(input_text(&f.app), expected);
    // The cursor stays after what went in, before the `b`.
    match f.app.modal() {
        Modal::Input(input) => assert_eq!(input.field.cursor(), 1 + 2 * (MAX_TITLE_CHARS - 2)),
        modal => panic!("not in an input: {modal:?}"),
    }
}

#[test]
fn a_paste_joins_its_lines() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    f.app.handle_paste("first line\r\n\r\nsecond   line\n");
    assert_eq!(input_text(&f.app), "first line second line");
}

#[test]
fn a_paste_keeps_the_spaces_at_its_ends() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "foo bar");
    for _ in 0..4 {
        f.app.handle_key(key(KeyCode::Left));
    }
    f.app.handle_paste(" baz");
    assert_eq!(input_text(&f.app), "foo baz bar");
}

#[test]
fn a_paste_only_counts_in_an_input() {
    let mut f = fixture();
    let before = render(&mut f.app, 60, 12);
    f.app.handle_paste("xD");
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(render(&mut f.app, 60, 12), before);
}

#[test]
fn a_paste_into_the_search_filters() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('s')));
    f.app.handle_paste("late");
    assert_eq!(f.app.search().filter(), "late");
}

#[test]
fn a_paste_that_adds_nothing_keeps_the_selection_in_a_search() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "o");
    let first = f.app.list().selected();
    f.app.handle_key(key(KeyCode::Down));
    let moved = f.app.list().selected();
    assert_ne!(moved, first);
    f.app.handle_paste("\n");
    assert_eq!(f.app.list().selected(), moved);
}

#[test]
fn an_older_title_cannot_grow_and_must_get_under_the_limit() {
    let mut f = fixture();
    let old = "a".repeat(MAX_TITLE_CHARS + 20);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title = old.clone();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.late);

    // Unchanged, it is fine.
    f.app.handle_key(key(KeyCode::Char('e')));
    type_text(&mut f.app, "a");
    assert_eq!(input_text(&f.app), old);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::SetTitle(f.late, old))
    );

    // Edited, it has to fit.
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(key(KeyCode::Backspace));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert!(render(&mut f.app, 200, 12).contains(&format!(
        "Title ({}/{MAX_TITLE_CHARS}):",
        MAX_TITLE_CHARS + 19
    )));
}

#[test]
fn long_prompts_shorten_when_narrow() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('d')));
    let screen = render(&mut f.app, 40, 10);
    let footer = without_band_end(&screen).last().unwrap().to_string();
    assert!(footer.starts_with(" Due: "), "{footer:?}");
}

/// Gives a task notes.
fn with_notes(f: &mut Fixture, id: TaskId, notes: &str) {
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == id).unwrap().notes_md = notes.into();
    set_tasks(&mut f.app, tasks);
}

fn shift_enter() -> KeyEvent {
    KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)
}

fn alt_enter() -> KeyEvent {
    KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)
}

fn notes_input(app: &App) -> (&super::super::app::Input, TaskId) {
    match app.modal() {
        Modal::Input(input) => match input.kind {
            InputKind::Notes(id) => (input, id),
            _ => panic!("unexpected {:?}", input.kind),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn n_opens_the_notes_in_an_input_and_enter_saves_them() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    // Empty notes.
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    let (input, id) = notes_input(&f.app);
    assert_eq!((id, input.field.text()), (f.later, ""));
    type_text(&mut f.app, "call Ana");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(notes_effect(f.later, "call Ana", ""))
    );
    assert_eq!(*f.app.modal(), Modal::None);

    // Single-line notes come prefilled, with the cursor at the end.
    let later = f.later;
    with_notes(&mut f, later, "call Ana");
    f.app.handle_key(key(KeyCode::Char('n')));
    let (input, _) = notes_input(&f.app);
    assert_eq!((input.field.text(), input.field.cursor()), ("call Ana", 8));
    type_text(&mut f.app, " today");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(notes_effect(f.later, "call Ana today", "call Ana"))
    );
}

#[test]
fn esc_cancels_the_notes_without_an_effect() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    type_text(&mut f.app, "x");
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_new_line_in_the_notes_is_typing_and_saving_them_may_write() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('n')));
    assert!(!f.app.key_may_write(shift_enter()));
    assert!(
        !f.app
            .key_may_write(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT))
    );
    assert!(f.app.key_may_write(key(KeyCode::Enter)));
}

#[test]
fn enter_on_an_empty_add_title_or_project_name_does_nothing_so_it_never_waits() {
    let enter = key(KeyCode::Enter);
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(!f.app.key_may_write(enter));
    type_text(&mut f.app, "  ");
    assert!(!f.app.key_may_write(enter), "whitespace is empty");
    type_text(&mut f.app, "x");
    assert!(f.app.key_may_write(enter));

    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(f.app.key_may_write(enter), "the title comes prefilled");
    f.app.handle_key(ctrl('u'));
    assert!(!f.app.key_may_write(enter));

    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(f.app.key_may_write(enter));
    f.app.handle_key(ctrl('u'));
    assert!(!f.app.key_may_write(enter));
}

#[test]
fn the_due_field_takes_a_time_and_shows_it_when_editing() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('d')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "viernes 9:15");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::set_due_at(
            &f.app,
            f.late,
            Some(day("2026-10-23")),
            NaiveTime::from_hms_opt(9, 15, 0)
        ))
    );

    // The field shows the whole value, the time included.
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    task.due_date = Some(day("2026-10-23"));
    task.due_time = NaiveTime::from_hms_opt(9, 15, 0);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('d')));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::set_due_at(
            &f.app,
            f.late,
            Some(day("2026-10-23")),
            NaiveTime::from_hms_opt(9, 15, 0)
        ))
    );

    // A day alone removes the time; a bad time is an error that keeps the input open.
    f.app.handle_key(key(KeyCode::Char('d')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "viernes");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::set_due_at(
            &f.app,
            f.late,
            Some(day("2026-10-23")),
            None
        ))
    );
    f.app.handle_key(key(KeyCode::Char('d')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "viernes 25:00");
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
}

#[test]
fn enter_on_an_empty_due_or_notes_still_may_write_because_it_clears_them() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('d')));
    assert!(f.app.key_may_write(key(KeyCode::Enter)));
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('n')));
    assert!(f.app.key_may_write(key(KeyCode::Enter)));
}

#[test]
fn the_notes_take_new_lines_with_shift_alt_enter_and_ctrl_j() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    type_text(&mut f.app, "a");
    assert_eq!(f.app.handle_key(shift_enter()), None);
    type_text(&mut f.app, "b");
    assert_eq!(f.app.handle_key(alt_enter()), None);
    type_text(&mut f.app, "c");
    assert_eq!(f.app.handle_key(ctrl('j')), None);
    assert_eq!(f.app.handle_key(ctrl('j')), None);
    type_text(&mut f.app, "d");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(notes_effect(f.later, "a\nb\nc\n\nd", ""))
    );
}

#[test]
fn only_the_end_of_the_notes_is_trimmed() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    f.app.handle_paste("  - item\r\n\r\n    indented\n\n");
    f.app.handle_key(ctrl('j'));
    type_text(&mut f.app, "  ");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(notes_effect(f.later, "  - item\n\n    indented", ""))
    );

    // The write succeeded, which drops the draft.
    f.app.drop_draft(DraftKey::Notes(f.later));
    // Nothing but whitespace clears the notes.
    let later = f.later;
    with_notes(&mut f, later, "x");
    f.app.handle_key(key(KeyCode::Char('n')));
    f.app.handle_key(key(KeyCode::Backspace));
    f.app.handle_key(ctrl('j'));
    type_text(&mut f.app, "  ");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(notes_effect(f.later, "", "x"))
    );
}

#[test]
fn a_paste_into_the_notes_keeps_its_line_breaks() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    f.app.handle_paste("one\r\ntwo\rthree  four");
    let (input, _) = notes_input(&f.app);
    assert_eq!(input.field.text(), "one\ntwo\nthree  four");
    assert_eq!(input.field.cursor(), input.field.text().len());
}

#[test]
fn up_and_down_move_between_the_lines_of_the_notes() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    f.app.handle_paste("abcd\nx\nefgh");
    // From the end of "efgh" (column 4) up to the short line, then the long one.
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 6);
    // The short line on the way does not lose the column.
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 4);
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(
        notes_input(&f.app).0.field.cursor(),
        0,
        "the first line goes to the start"
    );
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 11);
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        notes_input(&f.app).0.field.cursor(),
        11,
        "the last line goes to the end"
    );
    // Home, End and ctrl-a/e/k/u act on the line.
    f.app.handle_key(key(KeyCode::Home));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 7);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(ctrl('k'));
    assert_eq!(notes_input(&f.app).0.field.text(), "abcd\nx\ne");
    f.app.handle_key(ctrl('u'));
    assert_eq!(notes_input(&f.app).0.field.text(), "abcd\nx\n");
    f.app.handle_key(key(KeyCode::Up));
    f.app.handle_key(ctrl('e'));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 6);
    f.app.handle_key(ctrl('a'));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 5);
}

#[test]
fn up_and_down_move_by_the_rows_of_a_wrapped_note() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    let note = "one two three four five six seven eight nine ten eleven";
    f.app.handle_paste(note);
    let screen = render(&mut f.app, 30, 12);
    let rows = tail(&screen, 3);
    assert!(rows[2].ends_with("eleven"), "{screen}");
    let (x, y) = cursor(&mut f.app, 30, 12);
    // A row up on the screen, in the same line of text and as near the column as the
    // row allows.
    f.app.handle_key(key(KeyCode::Up));
    let (up_x, up_y) = cursor(&mut f.app, 30, 12);
    assert_eq!(up_y, y - 1, "{screen}");
    assert!(up_x <= x, "{screen}");
    let at = notes_input(&f.app).0.field.cursor();
    assert!(0 < at && at < note.len(), "{at}");
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(cursor(&mut f.app, 30, 12).1, y - 2);
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(cursor(&mut f.app, 30, 12), (x, y));
    // Ctrl+Home and Ctrl+End go to the ends of the text.
    f.app
        .handle_key(KeyEvent::new(KeyCode::Home, KeyModifiers::CONTROL));
    assert_eq!(notes_input(&f.app).0.field.cursor(), 0);
    f.app
        .handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::CONTROL));
    assert_eq!(notes_input(&f.app).0.field.cursor(), note.len());
}

#[test]
fn a_title_ignores_new_line_keys_and_up_does_not_change_it() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(key(KeyCode::Up));
    f.app.handle_key(ctrl('j'));
    assert_eq!(
        f.app.handle_key(alt_enter()),
        Some(Effect::SetTitle(f.later, "next week".into()))
    );
}

#[test]
fn a_long_note_scrolls_with_the_cursor() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('n')));
    let text: Vec<String> = (0..12).map(|i| format!("line {i:02}")).collect();
    f.app.handle_paste(&text.join("\n"));
    let screen = render(&mut f.app, 40, 12);
    assert!(
        without_band_end(&screen)
            .last()
            .unwrap()
            .ends_with("line 11"),
        "{screen}"
    );
    assert!(tail(&screen, 4)[0].starts_with('…'), "{screen}");
    for _ in 0..11 {
        f.app.handle_key(key(KeyCode::Up));
    }
    let screen = render(&mut f.app, 40, 12);
    assert!(tail(&screen, 4)[0].contains("line 00"), "{screen}");
}

fn add_title(app: &mut App, title: &str) -> Option<Effect> {
    type_text(app, title);
    app.handle_key(key(KeyCode::Enter))
}

#[test]
fn enter_closes_the_new_task_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(
        matches!(add_title(&mut f.app, "one"), Some(Effect::Add { title, .. }) if title == "one")
    );
    // Until the effect goes out the text stays, so that it can be taken with it.
    assert_eq!(input_text(&f.app), "one");
    let taken = f.app.take_added().unwrap();
    assert_eq!(taken.field.text(), "one");
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn esc_and_an_empty_enter_close_the_add_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);

    for text in ["", "   "] {
        f.app.handle_key(key(KeyCode::Char('a')));
        assert_eq!(add_title(&mut f.app, text), None);
        assert_eq!(*f.app.modal(), Modal::None);
    }
}

#[test]
fn subtasks_keep_their_parent_while_the_input_stays_open() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    for title in ["s1", "s2"] {
        match add_title(&mut f.app, title) {
            Some(Effect::Add { parent, .. }) => assert_eq!(parent, Some(f.today)),
            other => panic!("unexpected {other:?}"),
        }
        f.app.added();
    }
    assert_eq!(input_text(&f.app), "");
}

#[test]
fn the_subtask_input_stays_open_and_empties_once_sent() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    for title in ["s1", "s2"] {
        assert!(add_title(&mut f.app, title).is_some());
        let taken = f.app.take_added().unwrap();
        assert_eq!(taken.field.text(), title);
        assert_eq!(input_text(&f.app), "");
    }
    // The cursor is back at the start: typing goes to the empty input.
    type_text(&mut f.app, "x");
    assert_eq!(input_text(&f.app), "x");
    // After one subtask, an empty enter ends the run.
    f.app.added();
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn editing_inputs_still_close_on_enter() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    for key_char in ['e', 'd', 'n'] {
        f.app.handle_key(key(KeyCode::Char(key_char)));
        assert!(matches!(f.app.modal(), Modal::Input(_)));
        assert!(f.app.handle_key(key(KeyCode::Enter)).is_some() || *f.app.modal() == Modal::None);
        assert_eq!(*f.app.modal(), Modal::None, "{key_char}");
    }
}

#[test]
fn the_add_prompt_says_how_to_close_it() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("esc cancels"), "{screen}");
    type_text(&mut f.app, "abc");
    let screen = render(&mut f.app, 100, 20);
    assert!(
        screen.contains(&format!(
            "3/{MAX_TITLE_CHARS}, enter adds, tab dates, esc cancels"
        )),
        "{screen}"
    );
    let narrow = render(&mut f.app, 30, 20);
    assert!(
        narrow.contains(&format!("New task (3/{MAX_TITLE_CHARS}): abc")),
        "{narrow}"
    );
}

/// Opens the add input and submits `text`.
fn add_with(f: &mut Fixture, text: &str) -> Option<Effect> {
    f.app.handle_key(key(KeyCode::Char('a')));
    add_title(&mut f.app, text)
}

fn added(effect: Option<Effect>) -> (String, Option<NaiveDate>) {
    match effect {
        Some(Effect::Add { title, due, .. }) => (title, due),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_trailing_at_date_sets_the_due_date() {
    let cases = [
        ("Review @fri", "2026-10-23"),
        ("Review @viernes", "2026-10-23"),
        ("Review @today", TODAY),
        ("Review @mañana", "2026-10-20"),
        ("Review @+3d", "2026-10-22"),
        ("Review @2026-12-01", "2026-12-01"),
    ];
    for (text, due) in cases {
        let mut f = fixture();
        assert_eq!(
            added(add_with(&mut f, text)),
            ("Review".to_string(), Some(day(due))),
            "{text}"
        );
    }
}

#[test]
fn a_good_at_date_closes_the_input_once_sent() {
    let mut f = fixture();
    assert!(add_with(&mut f, "Review @fri").is_some());
    assert_eq!(input_text(&f.app), "Review @fri");
    assert_eq!(f.app.take_added().unwrap().field.text(), "Review @fri");
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn an_at_that_is_not_a_trailing_date_stays_in_the_title() {
    for text in [
        "Ask @someone about this",
        "Mail a@b.com",
        "Call on friday",
        "Ping @",
    ] {
        let mut f = fixture();
        assert_eq!(added(add_with(&mut f, text)), (text.to_string(), None));
    }
}

#[test]
fn an_unrecognized_at_date_keeps_the_input_as_typed() {
    let mut f = fixture();
    assert_eq!(add_with(&mut f, "Review @nonsense"), None);
    assert_eq!(input_text(&f.app), "Review @nonsense");
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_title_that_is_only_a_date_is_an_error() {
    let mut f = fixture();
    assert_eq!(add_with(&mut f, "@fri"), None);
    assert_eq!(input_text(&f.app), "@fri");
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_subtask_and_the_today_view_take_the_typed_date() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    match add_with(&mut f, "x @fri") {
        Some(Effect::Add { parent, due, .. }) => {
            assert_eq!(parent, Some(f.today));
            assert_eq!(due, Some(day("2026-10-23")));
        }
        other => panic!("unexpected {other:?}"),
    }
    f.app.handle_key(key(KeyCode::Esc));

    f.app.handle_key(key(KeyCode::Char('1')));
    match add_with(&mut f, "y @+3d") {
        // The typed date wins over the view's today.
        Some(Effect::Add { due, .. }) => assert_eq!(due, Some(day("2026-10-22"))),
        other => panic!("unexpected {other:?}"),
    }
}

fn shows_count(app: &mut App, chars: usize) -> bool {
    render(app, 200, 12).contains(&format!("({chars}/{MAX_TITLE_CHARS}"))
}

#[test]
fn the_add_count_leaves_out_the_trailing_at_date() {
    for (text, chars) in [
        ("abc @fri", 3),
        // A lone `@` is a date being typed, though Enter keeps it in the title.
        ("abc @", 3),
        ("abc @fri ", 3),
        ("Mail a@b.com", 12),
        ("Mail a@b.com @fri", 12),
        ("@fri", 0),
    ] {
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut f.app, text);
        assert!(shows_count(&mut f.app, chars), "{text}");
    }
}

#[test]
fn an_email_in_the_title_stays_when_a_date_follows() {
    let mut f = fixture();
    assert_eq!(
        added(add_with(&mut f, "Mail a@b.com @fri")),
        ("Mail a@b.com".to_string(), Some(day("2026-10-23")))
    );
}

#[test]
fn the_at_date_can_be_typed_after_a_title_at_the_limit() {
    let mut f = fixture();
    let longest = "a".repeat(MAX_TITLE_CHARS);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, &longest);
    type_text(&mut f.app, " @fri");
    assert_eq!(input_text(&f.app), format!("{longest} @fri"));
    assert!(shows_count(&mut f.app, MAX_TITLE_CHARS));

    // The title part is still full.
    f.app.handle_key(key(KeyCode::Home));
    type_text(&mut f.app, "b");
    assert_eq!(input_text(&f.app), format!("{longest} @fri"));

    assert_eq!(
        added(f.app.handle_key(key(KeyCode::Enter))),
        (longest, Some(day("2026-10-23")))
    );
}

#[test]
fn the_at_date_can_be_pasted_after_a_title_at_the_limit() {
    let mut f = fixture();
    let longest = "a".repeat(MAX_TITLE_CHARS);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, &longest);
    f.app.handle_paste(" @fri");
    assert_eq!(input_text(&f.app), format!("{longest} @fri"));
    // Words that are not a trailing date still count and get cut.
    f.app.handle_key(key(KeyCode::Home));
    f.app.handle_paste("bc ");
    assert_eq!(input_text(&f.app), format!("{longest} @fri"));
}

#[test]
fn the_title_edit_counts_an_at_word() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('e')));
    type_text(&mut f.app, " @fri");
    assert!(
        render(&mut f.app, 60, 12)
            .contains(&format!("Title (13/{MAX_TITLE_CHARS}): late one @fri"))
    );
}

#[test]
fn a_failed_add_keeps_the_text_and_shows_the_error_over_the_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let viewpoint = f.app.viewpoint();
    add_title(&mut f.app, "keep me");
    let taken = f.app.take_added().unwrap();
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(f.app.restore_added(&taken, &viewpoint));
    f.app.set_status("boom", true);
    assert_eq!(input_text(&f.app), "keep me");
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("boom"), "{screen}");
    assert!(screen.contains("keep me"), "{screen}");
}

#[test]
fn a_failed_add_does_not_reopen_the_prompt_elsewhere() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let viewpoint = f.app.viewpoint();
    add_title(&mut f.app, "keep me");
    let taken = f.app.take_added().unwrap();
    // Another view, or another input opened since: the prompt stays closed.
    f.app.handle_key(key(KeyCode::Tab));
    assert!(!f.app.restore_added(&taken, &viewpoint));
    assert_eq!(*f.app.modal(), Modal::None);
    f.app.handle_key(key(KeyCode::Char('/')));
    let here = f.app.viewpoint();
    assert!(!f.app.restore_added(&taken, &here));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
}

/// The id of the fixture's task called `title`.
fn task_called(app: &App, title: &str) -> TaskId {
    app.data()
        .tasks()
        .iter()
        .find(|t| t.title == title)
        .unwrap()
        .id
}

/// The project of the task the add input submits, from the view and row of the moment.
pub(super) fn add_project(app: &mut App) -> Option<ProjectId> {
    app.handle_key(key(KeyCode::Char('a')));
    let effect = add_title(app, "new");
    app.handle_key(key(KeyCode::Esc));
    match effect {
        Some(Effect::Add { project, .. }) => project,
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn global_views_add_to_the_home_project_whatever_row_is_selected() {
    let mut f = fixture();
    for (view, title) in [
        ('1', "other today"),
        ('2', "tomorrow thing"),
        ('3', "other today"),
    ] {
        f.app.handle_key(key(KeyCode::Char(view)));
        let id = task_called(&f.app, title);
        select(&mut f.app, id);
        assert_eq!(add_project(&mut f.app), Some(f.nudo), "view {view}");
    }
}

#[test]
fn without_a_home_project_global_views_add_to_the_inbox() {
    let mut f = Fixture::standard().without_home().build();
    f.app.handle_key(key(KeyCode::Char('3')));
    let id = task_called(&f.app, "other today");
    select(&mut f.app, id);
    let inbox = f.app.inbox();
    assert!(inbox.is_some());
    assert_eq!(add_project(&mut f.app), inbox);
}

#[test]
fn a_project_view_adds_to_its_project() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(add_project(&mut f.app), Some(f.other));
}

#[test]
fn with_icons_the_add_input_shows_its_project_as_a_rectangle() {
    let mut f = Fixture::standard().with_icons().build();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 60, 12);
    assert!(
        screen.contains(&format!("New task  nudo  (0/{MAX_TITLE_CHARS}):")),
        "{screen}"
    );
    assert!(
        !screen.contains('\u{e0b6}') && !screen.contains('\u{e0b4}'),
        "{screen}"
    );
}

#[test]
fn the_add_input_shows_the_project_it_adds_to() {
    let mut f = fixture();
    // A global view, on a task of another project: the home project.
    f.app.handle_key(key(KeyCode::Char('3')));
    let id = task_called(&f.app, "other today");
    select(&mut f.app, id);
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 60, 12);
    assert!(
        screen.contains(&format!("New task  nudo  (0/{MAX_TITLE_CHARS}):")),
        "{screen}"
    );
    f.app.handle_key(key(KeyCode::Esc));

    // A project view: that project.
    f.app.handle_key(key(KeyCode::Tab));
    f.app.handle_key(key(KeyCode::Tab));
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 60, 12);
    assert!(
        screen.contains(&format!("New task  other  (0/{MAX_TITLE_CHARS}):")),
        "{screen}"
    );
    f.app.handle_key(key(KeyCode::Esc));

    // No home project: the inbox, by its translated name.
    let mut f = Fixture::standard().without_home().build();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 60, 12);
    assert!(
        screen.contains(&format!("New task  Inbox  (0/{MAX_TITLE_CHARS}):")),
        "{screen}"
    );
    f.app.handle_key(key(KeyCode::Esc));

    // A subtask: its parent's project.
    f.app.handle_key(key(KeyCode::Char('3')));
    let id = task_called(&f.app, "other today");
    select(&mut f.app, id);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 100, 20);
    assert!(
        screen.contains(&format!("New subtask  other  (0/{MAX_TITLE_CHARS}")),
        "{screen}"
    );
}

#[test]
fn the_project_pill_goes_before_the_counter_when_room_is_short() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "abc");
    // Room for the counter and the pill, not for the explanation.
    let screen = render(&mut f.app, 50, 12);
    assert!(
        screen.contains(&format!("New task  nudo  (3/{MAX_TITLE_CHARS}): abc")),
        "{screen}"
    );
    // Room for the counter only.
    let screen = render(&mut f.app, 30, 12);
    assert!(
        screen.contains(&format!("New task (3/{MAX_TITLE_CHARS}): abc")),
        "{screen}"
    );
}

#[test]
fn a_long_project_name_is_cut_in_the_add_input() {
    let mut f = fixture();
    let long = "a project with a very long name";
    edit_projects(&mut f.app, |projects| {
        projects[0].project.name = long.into();
    });
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 100, 12);
    // The row of date buttons is the last one.
    let line = tail(&screen, 2)[0];
    assert!(
        line.contains(&format!(
            "New task  a project with a ve…  (0/{MAX_TITLE_CHARS}"
        )),
        "{screen}"
    );
    assert!(!line.contains(long), "{screen}");
    // The cursor goes right after the prompt, past the space the render trims.
    let end = unicode_width::UnicodeWidthStr::width(line) + 1;
    assert!(line.ends_with("):"), "{screen}");
    assert_eq!(cursor(&mut f.app, 100, 12).0 as usize, end);
}

#[test]
fn a_click_on_the_text_of_an_input_puts_the_cursor_there() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('e')));
    let title = input_text(&f.app).to_owned();
    let screen = render(&mut f.app, 80, 24);
    // The last occurrence of the title is the one in the footer.
    let lines: Vec<&str> = screen.lines().collect();
    let y = lines.iter().rposition(|l| l.contains(&title)).unwrap();
    let line = lines[y];
    let x = line[..line.rfind(&title).unwrap()].chars().count();
    let at = (u16::try_from(x).unwrap() + 2, u16::try_from(y).unwrap());
    assert_eq!(click(&mut f.app, at), None);
    assert_eq!(cursor(&mut f.app, 80, 24), at);
    assert_eq!(input_text(&f.app), title, "a click types nothing");
}

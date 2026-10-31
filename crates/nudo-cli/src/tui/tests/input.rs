use super::*;

#[test]
fn adding_a_task_and_a_subtask() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "Write tests");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Add {
            project: Some(f.nudo),
            parent: None,
            title: "Write tests".into(),
            due_today: false,
        })
    );
    assert_eq!(f.app.mode, Mode::Normal);

    // In an open subtask, a adds to its parent (one level only).
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "x");
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Command::Add { parent, .. }) => assert_eq!(parent, Some(f.today)),
        other => panic!("unexpected {other:?}"),
    }

    // Adding from Today dates the task today.
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    match &f.app.mode {
        Mode::Input(input) => {
            assert!(matches!(
                input.kind,
                InputKind::Add {
                    due_today: true,
                    ..
                }
            ))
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
        Some(Command::SetTitle(f.later, "Revisar ñanú".into()))
    );

    // Esc cancels without a command; empty titles are ignored.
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
        Some(Command::SetTitle(f.later, "Xuno dos".into()))
    );

    // While searching, Ctrl-W updates the live filter.
    f.app.handle_key(key(KeyCode::Char('/')));
    type_text(&mut f.app, "uno dos");
    f.app.handle_key(ctrl('w'));
    assert_eq!(f.app.filter, "uno ");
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
        Some(Command::Add { title, .. }) => assert_eq!(title, "ab@"),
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
        Some(Command::SetDue(f.late, "viernes".into()))
    );

    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('z'))),
        None,
        "other keys wait"
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Command::Delete(f.late))
    );
    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn long_input_scrolls_sideways_with_the_cursor() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "abcdefghijklmnopqrstuvwxyz");
    let footer = |app: &App| render(app, 30, 10).lines().last().unwrap().to_string();
    // The end stays in view, with the hidden start marked.
    assert_eq!(footer(&f.app), " New task: …jklmnopqrstuvwxyz");
    // Moving left does not scroll until the cursor reaches the edge.
    for _ in 0..10 {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(footer(&f.app), " New task: …jklmnopqrstuvwxyz");
    for _ in 0..10 {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(footer(&f.app), " New task: …ghijklmnopqrstuvw…");
    f.app.handle_key(key(KeyCode::Home));
    assert_eq!(footer(&f.app), " New task: abcdefghijklmnopqr…");
}

#[test]
fn long_prompts_shorten_when_narrow() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('d')));
    let footer = render(&f.app, 40, 10).lines().last().unwrap().to_string();
    assert!(footer.starts_with(" Due: "), "{footer:?}");
}

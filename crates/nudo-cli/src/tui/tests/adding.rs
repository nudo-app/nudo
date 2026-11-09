use super::*;
use crate::client::tests::nudod;

#[test]
fn adding_over_a_server_closes_the_input_and_selects_the_task() {
    let client = nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();

    for title in ["first", "second"] {
        app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut app, title);
        let command = app.handle_key(key(KeyCode::Enter)).unwrap();
        crate::tui::apply(&client, &mut app, command, |_, _| Ok(None));
        assert_eq!(app.modal, Modal::None);
        assert_eq!(app.selected_task().map(|t| t.title.as_str()), Some(title));
    }
    assert!(titles(&app).contains(&"first".to_string()));
    assert!(titles(&app).contains(&"second".to_string()));
}

#[test]
fn a_failed_add_over_a_server_reopens_the_prompt_with_the_text() {
    let client = nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut app, "lost?");
    let command = app.handle_key(key(KeyCode::Enter)).unwrap();
    let Command::Add {
        parent,
        due_today,
        due,
        ..
    } = command
    else {
        panic!("{command:?}");
    };
    // A project the server does not know.
    let command = Command::Add {
        project: Some(Uuid::now_v7()),
        parent,
        title: "lost?".into(),
        due_today,
        due,
    };
    crate::tui::apply(&client, &mut app, command, |_, _| Ok(None));
    match &app.modal {
        Modal::Input(input) => {
            assert!(matches!(input.kind, InputKind::Add { parent: None, .. }));
            assert_eq!(input.field.text(), "lost?");
            assert_eq!(input.field.cursor(), 5);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(app.status.as_ref().is_some_and(|s| s.error));
}

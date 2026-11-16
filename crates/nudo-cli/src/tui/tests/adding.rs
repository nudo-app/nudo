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
        let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
        crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
        assert_eq!(*app.modal(), Modal::None);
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
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    let Effect::Add { parent, due, .. } = effect else {
        panic!("{effect:?}");
    };
    // A project the server does not know.
    let effect = Effect::Add {
        project: Some(ProjectId::now_v7()),
        parent,
        title: "lost?".into(),
        due,
        labels: Vec::new(),
    };
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    match app.modal() {
        Modal::Input(input) => {
            assert!(matches!(input.kind, InputKind::Add { parent: None, .. }));
            assert_eq!(input.field.text(), "lost?");
            assert_eq!(input.field.cursor(), 5);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(app.chrome().status().is_some_and(|s| s.error));
}

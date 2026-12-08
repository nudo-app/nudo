//! Layout of the Spanish text, which is longer than English. The checks every language
//! shares come from `language_layout_tests!`; see `language.rs` for how they run.

use super::language::{each_size, speak};
use super::*;

language_layout_tests!("es");

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_sidebar_shows_the_translated_inbox_and_views() {
    speak("es");
    let mut f = fixture();
    let screen = super::layout::sidebar_of(&render(&mut f.app, 100, 30));
    for name in ["Hoy", "Próximas", "Todas", "Bandeja de entrada", "nudo"] {
        assert!(screen.contains(name), "{name} in:\n{screen}");
    }
    assert!(!screen.contains("Inbox"), "{screen}");
    assert_eq!(
        f.app.view_title(View::Project(f.app.inbox().unwrap())),
        "Bandeja de entrada"
    );
    each_size(&mut f.app, |_, _, _| {});
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_main_screen_has_spanish_text() {
    speak("es");
    let mut f = fixture();
    for height in [11, 16] {
        let screen = render(&mut f.app, 100, height);
        assert!(screen.contains("⏷ Vencidas"), "{screen}");
        assert!(screen.contains("ayuda"), "{screen}");
    }
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_detail_is_in_spanish() {
    speak("es");
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 100, 34);
    assert!(screen.contains("proyecto"), "{screen}");
    assert!(screen.contains("vence"), "{screen}");
    assert!(screen.contains("SUBTAREAS"), "{screen}");
    assert!(
        screen.contains("Aún no hay. Pulsa n para escribir."),
        "{screen}"
    );
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn dates_use_spanish_names() {
    speak("es");
    let mut f = fixture();
    let screen = render(&mut f.app, 100, 24);
    assert!(screen.contains("15 oct"), "{screen}");
    assert!(screen.contains("sáb"), "{screen}");
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_help_and_pickers_are_in_spanish() {
    speak("es");
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&mut f.app, 60, 80);
    assert!(screen.contains("teclas"), "{screen}");
    assert!(screen.contains("esc cerrar"), "{screen}");
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('g')));
    let screen = render(&mut f.app, 60, 16);
    assert!(screen.contains("Ir a un proyecto"), "{screen}");
    assert!(screen.contains("enter abrir   esc cancelar"), "{screen}");
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('m')));
    let screen = render(&mut f.app, 60, 16);
    assert!(screen.contains("Mover “"), "{screen}");
    assert!(screen.contains("enter mover   esc cancelar"), "{screen}");
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_delete_question_is_in_spanish() {
    speak("es");
    let f = fixture();
    let mut app = f.app;
    app.ask(asking_project(f.nudo, "nudo", 1, 0));
    let screen = render(&mut app, 100, 16);
    assert!(
        screen.contains("¿Borrar el proyecto “nudo” y su única tarea"),
        "{screen}"
    );
    app.ask(asking_project(f.nudo, "nudo", 3, 9));
    let screen = render(&mut app, 100, 16);
    assert!(
        screen.contains("sus 12 tareas (3 pendientes, 9 completadas)? y/n"),
        "{screen}"
    );
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_task_delete_question_is_in_spanish() {
    speak("es");
    let f = fixture();
    let mut app = f.app;
    for (open, completed, question) in [
        (0, 0, "¿Borrar la tarea “leche”? y/n"),
        (
            1,
            0,
            "¿Borrar la tarea “leche” y su única subtarea (1 pendiente)? y/n",
        ),
        (
            1,
            2,
            "¿Borrar la tarea “leche” y sus 3 subtareas (1 pendiente, 2 completadas)? y/n",
        ),
    ] {
        app.ask(asking_task(f.today, "leche", open, completed));
        let screen = render(&mut app, 100, 16);
        assert!(screen.contains(question), "{screen}");
    }
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_add_input_names_the_inbox_in_spanish() {
    speak("es");
    let mut f = Fixture::standard().without_home().build();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains(" Bandeja de entrada "), "{screen}");
}

/// The worker brings back what an effect did, and the footer puts it into words in the
/// language of the session.
#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn the_footer_tells_what_an_effect_did_in_spanish() {
    use crate::tui::runtime::effect::Feedback;
    use crate::tui::runtime::write::feedback_text;
    use crate::tui::shared::undo::Undo;

    speak("es");
    let id = TaskId::now_v7();
    for (feedback, text) in [
        (
            Feedback::Done("leche".into()),
            "Completada: leche, u para deshacer",
        ),
        (
            Feedback::Moved("nudo".into()),
            "Movida a nudo, u para deshacer",
        ),
        (Feedback::NotesSaved, "Notas guardadas"),
        (Feedback::Commented { ready: false }, "Comentario añadido"),
        (Feedback::CommentEdited, "Comentario editado"),
        (Feedback::CommentDeleted, "Comentario borrado"),
        (Feedback::DependencyAdded, "Dependencia añadida"),
        (Feedback::DependencyRemoved, "Dependencia quitada"),
        (
            Feedback::Undone {
                what: Undo::Deleted { id },
                more: true,
            },
            "Deshecho: borrado, u para deshacer más",
        ),
    ] {
        assert_eq!(feedback_text(&feedback), text, "{feedback:?}");
    }
}

#[test]
#[ignore = "run by run_in_child, in a process that speaks the language"]
fn a_dependency_cycle_is_refused_in_spanish() {
    use super::undo::{run, server, session, status};

    speak("es");
    let s = server();
    let (first, second) = (s.add("primera"), s.add("segunda"));
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    let (a, b) = (first.id, second.id);
    run(&s, &mut app, |_| Effect::AddDependency {
        task: a,
        depends_on: b,
    });
    run(&s, &mut app, |_| Effect::AddDependency {
        task: b,
        depends_on: a,
    });
    let (text, error) = status(&app);
    assert!(error, "{text}");
    assert_eq!(
        text,
        format!(
            "la tarea {} no puede depender de la tarea {}: sería un ciclo",
            nudo_core::model::short_id(&b),
            nudo_core::model::short_id(&a)
        )
    );
}

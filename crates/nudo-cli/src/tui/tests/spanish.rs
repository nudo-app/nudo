//! Layout of the Spanish text, which is longer than English. The checks every language
//! shares come from `language_layout_tests!`; see `language.rs` for how they run.

use super::language::{each_size, speak};
use super::*;

language_layout_tests!("es");

#[test]
#[ignore]
fn the_sidebar_shows_the_translated_inbox_and_views() {
    speak("es");
    let f = fixture();
    let screen = super::layout::sidebar_of(&render(&f.app, 100, 30));
    for name in ["Hoy", "Próximas", "Todas", "Bandeja de entrada", "nudo"] {
        assert!(screen.contains(name), "{name} in:\n{screen}");
    }
    assert!(!screen.contains("Inbox"), "{screen}");
    assert_eq!(
        f.app.view_title(View::Project(f.app.inbox().unwrap())),
        "Bandeja de entrada"
    );
    each_size(&f.app, |_, _, _| {});
}

#[test]
#[ignore]
fn the_main_screen_has_spanish_text() {
    speak("es");
    let f = fixture();
    for height in [10, 16] {
        let screen = render(&f.app, 100, height);
        assert!(screen.contains("▾ Vencidas"), "{screen}");
        assert!(screen.contains("ayuda"), "{screen}");
    }
}

#[test]
#[ignore]
fn the_detail_is_in_spanish() {
    speak("es");
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&f.app, 100, 24);
    assert!(screen.contains("proyecto"), "{screen}");
    assert!(screen.contains("vence"), "{screen}");
    assert!(screen.contains("Subtareas"), "{screen}");
    assert!(
        screen.contains("Aún no hay. Pulsa n para escribir."),
        "{screen}"
    );
}

#[test]
#[ignore]
fn dates_use_spanish_names() {
    speak("es");
    let f = fixture();
    let screen = render(&f.app, 100, 24);
    assert!(screen.contains("15 oct"), "{screen}");
    assert!(screen.contains("sáb"), "{screen}");
}

#[test]
#[ignore]
fn the_help_and_pickers_are_in_spanish() {
    speak("es");
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&f.app, 60, 40);
    assert!(
        screen.contains("teclas · cualquier tecla cierra"),
        "{screen}"
    );
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('g')));
    let screen = render(&f.app, 60, 16);
    assert!(screen.contains("Ir a un proyecto"), "{screen}");
    assert!(screen.contains("enter abrir · esc cancelar"), "{screen}");
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('m')));
    let screen = render(&f.app, 60, 16);
    assert!(screen.contains("Mover “"), "{screen}");
    assert!(screen.contains("enter mover · esc cancelar"), "{screen}");
}

#[test]
#[ignore]
fn the_delete_question_is_in_spanish() {
    speak("es");
    let f = fixture();
    let mut app = f.app;
    app.mode = Mode::ConfirmDeleteProject {
        id: f.nudo,
        name: "nudo".into(),
        open: 1,
        completed: 0,
    };
    let screen = render(&app, 100, 16);
    assert!(
        screen.contains("¿Borrar el proyecto “nudo” y su única tarea"),
        "{screen}"
    );
    app.mode = Mode::ConfirmDeleteProject {
        id: f.nudo,
        name: "nudo".into(),
        open: 3,
        completed: 9,
    };
    let screen = render(&app, 100, 16);
    assert!(
        screen.contains("sus 12 tareas (3 pendientes, 9 completadas)? y/n"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn the_task_delete_question_is_in_spanish() {
    speak("es");
    let f = fixture();
    let mut app = f.app;
    let asking = |open, completed| Mode::ConfirmDeleteTask {
        id: f.today,
        title: "leche".into(),
        open,
        completed,
    };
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
        app.mode = asking(open, completed);
        let screen = render(&app, 100, 16);
        assert!(screen.contains(question), "{screen}");
    }
}

#[test]
#[ignore]
fn the_add_input_names_the_inbox_in_spanish() {
    speak("es");
    let mut f = fixture();
    f.app.home_project = None;
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    let screen = render(&f.app, 100, 20);
    assert!(screen.contains(" Bandeja de entrada "), "{screen}");
}

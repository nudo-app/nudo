//! Layout of the Spanish text, which is longer than English.
//!
//! The language loader is process-wide and the other tests expect English, so the
//! checks live in `es_*` tests that are ignored by default and run by
//! [`spanish_layouts_hold`] in a process of their own, with `NUDO_LANG=es`.

use std::process::Command as Process;
use std::sync::Once;

use unicode_width::UnicodeWidthStr;

use super::layout::sidebar_of;
use super::*;
use crate::tui::keymap;

const IN_SPANISH: &str = "NUDO_TEST_IN_SPANISH";
const WIDTHS: [u16; 4] = [20, 30, 40, 60];
const HEIGHTS: [u16; 3] = [6, 10, 16];

/// Runs the `es_*` tests in a child process that speaks Spanish.
#[test]
fn spanish_layouts_hold() {
    let output = Process::new(std::env::current_exe().unwrap())
        .args(["--ignored", "tui::tests::spanish::es_"])
        .env(IN_SPANISH, "1")
        .env("NUDO_LANG", "es")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !stdout.contains(" 0 passed"),
        "no Spanish test ran:\n{stdout}"
    );
}

/// Selects Spanish for this process. Only the child process of the test above may call it.
fn spanish() {
    static ONCE: Once = Once::new();
    assert!(
        std::env::var_os(IN_SPANISH).is_some(),
        "the es_ tests run through spanish_layouts_hold"
    );
    ONCE.call_once(|| crate::i18n::init(None));
}

fn last_rows(screen: &str, rows: usize) -> Vec<String> {
    let all: Vec<&str> = screen.lines().collect();
    all[all.len().saturating_sub(rows)..]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// Draws every screen of the fixture at every size: nothing may panic.
fn each_size(app: &App, check: impl Fn(u16, u16, &str)) {
    for width in WIDTHS {
        for height in HEIGHTS {
            check(width, height, &render(app, width, height));
        }
    }
}

#[test]
#[ignore]
fn es_the_sidebar_shows_the_translated_inbox_and_views() {
    spanish();
    let f = fixture();
    let screen = sidebar_of(&render(&f.app, 100, 30));
    for name in ["Hoy", "Próximas", "Todas", "Bandeja de entrada", "nudo"] {
        assert!(screen.contains(name), "{name} in:\n{screen}");
    }
    assert!(!screen.contains("Inbox"), "{screen}");
    // The stored name is untouched and still the one used for sorting.
    assert_eq!(f.app.projects[2].project.name, "Inbox");
    assert_eq!(
        f.app.view_title(View::Project(f.app.inbox().unwrap())),
        "Bandeja de entrada"
    );
    // Every view fits the sidebar with its counts.
    for row in screen.lines().filter(|l| l.contains("Bandeja")) {
        assert!(row.contains("Bandeja de entrada"), "{row}");
    }
    each_size(&f.app, |_, _, _| {});
}

#[test]
#[ignore]
fn es_the_main_screen_has_spanish_text_at_narrow_widths() {
    spanish();
    let f = fixture();
    for height in [10, 16] {
        let screen = render(&f.app, 100, height);
        assert!(screen.contains("▾ Vencidas"), "{screen}");
        assert!(screen.contains("ayuda"), "{screen}");
    }
    each_size(&f.app, |width, _, screen| {
        for line in screen.lines() {
            assert!(line.width() <= width as usize, "{line}");
        }
    });
}

#[test]
#[ignore]
fn es_the_footer_keeps_help_and_the_first_hints() {
    spanish();
    for focus in ["list", "sidebar", "detail"] {
        let mut f = fixture();
        match focus {
            "sidebar" => {
                f.app.handle_key(key(KeyCode::Left));
            }
            "detail" => {
                select(&mut f.app, f.today);
                f.app.handle_key(key(KeyCode::Right));
                f.app.handle_key(key(KeyCode::Right));
                assert_eq!(f.app.focus, Focus::Detail);
            }
            _ => {}
        }
        for width in WIDTHS {
            let screen = render(&f.app, width, 16);
            let footer = last_rows(&screen, 1).remove(0);
            // `? ayuda` is the hint that must never be dropped.
            assert!(footer.contains("? ayuda"), "{focus} at {width}: {footer}");
        }
        let footer = last_rows(&render(&f.app, 60, 16), 1).remove(0);
        let shown = footer.matches(' ').count();
        assert!(shown > 4, "{focus}: {footer}");
        let at_100 = last_rows(&render(&f.app, 100, 16), 1).remove(0);
        assert!(at_100.contains("añadir") || focus != "list", "{at_100}");
    }
}

#[test]
#[ignore]
fn es_detail_labels_leave_room_before_their_values() {
    spanish();
    // A label as wide as the column would touch its value.
    for label in [
        fl!("tui-field-id"),
        fl!("tui-field-project"),
        fl!("tui-field-parent"),
        fl!("tui-field-due"),
        fl!("tui-field-created"),
        fl!("tui-field-done"),
        fl!("cli-detail-done"),
    ] {
        assert!(label.width() < ui::LABEL_WIDTH, "{label}");
    }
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
    each_size(&f.app, |_, _, _| {});
}

#[test]
#[ignore]
fn es_dates_use_spanish_names() {
    spanish();
    let f = fixture();
    let screen = render(&f.app, 100, 24);
    assert!(screen.contains("15 oct"), "{screen}");
    assert!(screen.contains("sáb"), "{screen}");
}

#[test]
#[ignore]
fn es_help_rows_fit_the_popup() {
    spanish();
    let room = ui::POPUP_WIDTH as usize - 2;
    let long: Vec<String> = keymap::help_rows()
        .map(|(keys, what)| format!(" {keys:<10}{what}"))
        .filter(|row| row.width() > room)
        .collect();
    assert!(
        long.is_empty(),
        "do not fit the help popup:\n{}",
        long.join("\n")
    );
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    assert_eq!(f.app.mode, Mode::Help);
    let screen = render(&f.app, 60, 40);
    assert!(
        screen.contains("teclas · cualquier tecla cierra"),
        "{screen}"
    );
    assert!(screen.contains("Bandeja de entrada"), "{screen}");
    each_size(&f.app, |_, _, _| {});
}

#[test]
#[ignore]
fn es_pickers_show_their_titles_and_hints() {
    spanish();
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('g')));
    let screen = render(&f.app, 60, 16);
    assert!(screen.contains("Ir a un proyecto"), "{screen}");
    assert!(screen.contains("enter abrir · esc cancelar"), "{screen}");
    assert!(screen.contains("Bandeja de entrada"), "{screen}");
    each_size(&f.app, |_, _, _| {});
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('m')));
    let screen = render(&f.app, 60, 16);
    assert!(screen.contains("Mover “"), "{screen}");
    assert!(screen.contains("enter mover · esc cancelar"), "{screen}");
    each_size(&f.app, |_, _, _| {});
}

#[test]
#[ignore]
fn es_input_footers_keep_room_to_type() {
    spanish();
    let open = |keys: &[KeyCode]| {
        let mut f = fixture();
        for code in keys {
            f.app.handle_key(key(*code));
        }
        assert!(matches!(f.app.mode, Mode::Input(_)), "{keys:?}");
        f
    };
    let cases = [
        ("add", open(&[KeyCode::Char('a')])),
        ("title", open(&[KeyCode::Char('e')])),
        ("due", open(&[KeyCode::Char('d')])),
        ("notes", open(&[KeyCode::Char('n')])),
        ("search", open(&[KeyCode::Char('s')])),
        ("rename", {
            let mut f = fixture();
            f.app.handle_key(key(KeyCode::Left));
            f.app.handle_key(key(KeyCode::Char('e')));
            assert!(matches!(f.app.mode, Mode::Input(_)));
            f
        }),
        ("subtask", {
            let mut f = fixture();
            select(&mut f.app, f.today);
            f.app.handle_key(key(KeyCode::Right));
            f.app.handle_key(key(KeyCode::Right));
            f.app.handle_key(key(KeyCode::Char('a')));
            assert!(matches!(
                &f.app.mode,
                Mode::Input(input) if input.prompt().0 == "Nueva subtarea"
            ));
            f
        }),
    ];
    for (name, mut f) in cases {
        type_text(&mut f.app, "xyz");
        for width in WIDTHS {
            for height in HEIGHTS {
                let screen = render(&f.app, width, height);
                for line in screen.lines() {
                    assert!(line.width() <= width as usize, "{name}: {line}");
                }
                // Past the narrowest sizes the typed text is on the screen, which means
                // the prompt left room for it.
                if width >= 40 {
                    let footer = last_rows(&screen, footer_rows(height)).join("\n");
                    assert!(
                        footer.contains("xyz"),
                        "{name} at {width}x{height}:\n{screen}"
                    );
                }
            }
        }
    }
}

/// Rows the footer may take at this height (a third of it, at least one).
fn footer_rows(height: u16) -> usize {
    (height as usize / 3).clamp(1, 5)
}

#[test]
#[ignore]
fn es_the_delete_question_keeps_its_answer_in_view() {
    spanish();
    let f = fixture();
    let mut app = f.app;
    for (open, completed) in [(1, 0), (0, 1), (3, 9), (1, 1)] {
        app.mode = Mode::ConfirmDeleteProject {
            id: f.nudo,
            name: "nudo".into(),
            open,
            completed,
        };
        for width in WIDTHS {
            for height in HEIGHTS {
                let screen = render(&app, width, height);
                assert!(
                    screen.trim_end().ends_with("y/n"),
                    "{width}x{height}:\n{screen}"
                );
            }
        }
    }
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

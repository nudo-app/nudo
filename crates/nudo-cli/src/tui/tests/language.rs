//! Layout checks shared by the tests of every translated language.
//!
//! The language loader is process-wide and the other tests expect English, so the
//! checks of a language live in a module of ignored tests that [`run_in_child`] runs
//! in a process of their own, with `NUDO_LANG` set. A language module calls
//! `language_layout_tests!("xx")` for the checks every language shares and adds its own
//! tests, each starting with [`speak`].

use std::process::Command as Process;
use std::sync::Once;

use i18n_embed::LanguageLoader;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use nudo_core::model::Rgb;

use super::*;
use crate::tui::shared::keymap;

const IN_LANGUAGE: &str = "NUDO_TEST_LANGUAGE";
pub(super) const WIDTHS: [u16; 4] = [20, 30, 40, 60];
pub(super) const HEIGHTS: [u16; 3] = [7, 10, 16];

/// Runs the ignored tests of `module` (a `module_path!()`) in a child process that speaks
/// `lang`.
pub(super) fn run_in_child(module: &str, lang: &str) {
    // `module_path!()` starts with the crate's name; the test filter does not.
    let filter = module.split_once("::").map_or(module, |(_, rest)| rest);
    let output = Process::new(std::env::current_exe().unwrap())
        .args(["--ignored", filter])
        .env(IN_LANGUAGE, lang)
        .env("NUDO_LANG", lang)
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
        "no {lang} test ran:\n{stdout}"
    );
}

/// Selects `lang` for this process. Only the child process of [`run_in_child`] may call it.
pub(super) fn speak(lang: &str) {
    static ONCE: Once = Once::new();
    assert_eq!(
        std::env::var(IN_LANGUAGE).as_deref(),
        Ok(lang),
        "the {lang} tests run through their layouts_hold test"
    );
    ONCE.call_once(|| crate::i18n::init(None));
    assert_eq!(
        crate::i18n::LOADER.current_language().to_string(),
        lang,
        "the {lang} catalog did not load"
    );
}

/// The checks every language shares, as ignored tests of the module that calls it.
macro_rules! language_layout_tests {
    ($lang:literal) => {
        #[test]
        fn layouts_hold() {
            super::language::run_in_child(module_path!(), $lang);
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_sidebar_fits_with_the_translated_inbox() {
            super::language::speak($lang);
            super::language::sidebar_fits();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn no_screen_is_wider_than_the_terminal() {
            super::language::speak($lang);
            super::language::nothing_overflows();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_footer_keeps_help_and_the_first_hints() {
            super::language::speak($lang);
            super::language::footer_keeps_help();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn detail_labels_leave_room_before_their_values() {
            super::language::speak($lang);
            super::language::detail_labels_fit();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn help_rows_fit_the_popup() {
            super::language::speak($lang);
            super::language::help_rows_fit();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn pickers_fit() {
            super::language::speak($lang);
            super::language::pickers_fit();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_sidebar_search_fits_its_column() {
            super::language::speak($lang);
            super::language::sidebar_search_fits();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_date_buttons_write_words_the_parser_reads() {
            super::language::speak($lang);
            super::language::date_buttons_parse();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn input_footers_keep_room_to_type() {
            super::language::speak($lang);
            super::language::input_footers_keep_room("xyz");
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn input_footers_keep_room_for_wide_text() {
            super::language::speak($lang);
            super::language::input_footers_keep_room("中文标题");
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_delete_question_keeps_its_answer_in_view() {
            super::language::speak($lang);
            super::language::delete_question_keeps_its_answer();
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_dashboard_fits_in_every_tab() {
            super::language::speak($lang);
            super::language::dashboard_fits();
        }
    };
}

pub(super) fn last_rows(screen: &str, rows: usize) -> Vec<String> {
    let all = without_band_end(screen);
    all[all.len().saturating_sub(rows)..]
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Draws the app at every size: nothing may panic.
pub(super) fn each_size(app: &mut App, check: impl Fn(u16, u16, &str)) {
    for width in WIDTHS {
        for height in HEIGHTS {
            check(width, height, &render(app, width, height));
        }
    }
}

/// The text of `line` that fits `cells` columns.
fn first_cells(line: &str, cells: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in line.chars() {
        used += c.width().unwrap_or(0);
        if used > cells {
            break;
        }
        out.push(c);
    }
    out
}

/// Asserts that no line of the screen is wider than the terminal, in display cells.
fn assert_fits(screen: &str, width: u16, what: &str) {
    for line in screen.lines() {
        assert!(
            line.width() <= width as usize,
            "{what}: {line:?} is wider than {width}"
        );
    }
}

/// Rows the footer may take at this height (a third of it, at least one).
fn footer_rows(height: u16) -> usize {
    (height as usize / 3).clamp(1, 5)
}

fn in_detail() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    f
}

pub(super) fn sidebar_fits() {
    let mut f = fixture();
    let inbox = crate::i18n::project_name(&f.app.data().projects()[2].project).into_owned();
    assert_ne!(inbox, "Inbox");
    // The stored name is untouched.
    assert_eq!(f.app.data().projects()[2].project.name, "Inbox");
    let screen = render(&mut f.app, 100, 30);
    let sidebar: Vec<String> = screen
        .lines()
        .skip(1)
        .map(|l| first_cells(l, view::SIDEBAR_WIDTH as usize))
        .collect();
    let sidebar = sidebar.join("\n");
    for name in [
        fl!("tui-view-today"),
        fl!("tui-view-upcoming"),
        fl!("tui-view-all"),
        inbox,
        "nudo".to_string(),
    ] {
        assert!(sidebar.contains(&name), "{name} in:\n{sidebar}");
    }
    for row in sidebar.lines() {
        assert!(row.width() <= view::SIDEBAR_WIDTH as usize, "{row}");
    }
    each_size(&mut f.app, |_, _, _| {});
}

pub(super) fn nothing_overflows() {
    let mut f = fixture();
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "list");
    });
    let mut f = in_detail();
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "detail");
    });
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "sidebar");
    });
}

pub(super) fn footer_keeps_help() {
    for focus in ["list", "sidebar", "detail"] {
        let mut f = fixture();
        match focus {
            "sidebar" => {
                f.app.handle_key(key(KeyCode::Left));
            }
            "detail" => f = in_detail(),
            _ => {}
        }
        let help = format!("? {}", fl!("tui-hint-help"));
        for width in WIDTHS {
            let screen = render(&mut f.app, width, 16);
            let footer = last_rows(&screen, 1).remove(0);
            // The help hint must never be dropped, nor cut in the middle.
            assert!(footer.contains(&help), "{focus} at {width}: {footer}");
            assert!(footer.width() <= width as usize, "{focus}: {footer}");
        }
        // Some hint besides help fits, on the help's row or the one above it.
        let footer = last_rows(&render(&mut f.app, 60, 16), 2).join("\n");
        let (key, what) = view::hints::footer_hints(f.app.hint_context()).remove(0);
        assert!(
            footer.contains(&format!("{key} {what}")),
            "{focus}: {footer}"
        );
        let at_100 = last_rows(&render(&mut f.app, 100, 16), 2).join("\n");
        assert!(
            focus != "list" || at_100.contains(&fl!("tui-hint-add")),
            "{at_100}"
        );
    }
}

pub(super) fn detail_labels_fit() {
    // A label as wide as the column would touch its value.
    for label in [
        fl!("tui-field-id"),
        fl!("tui-field-depends-on"),
        fl!("tui-field-waiting"),
        fl!("tui-field-project"),
        fl!("tui-field-parent"),
        fl!("tui-field-due"),
        fl!("tui-field-created"),
        fl!("tui-field-done"),
        fl!("cli-detail-done"),
    ] {
        assert!(label.width() < view::detail::LABEL_WIDTH, "{label}");
    }
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 100, 34);
    for text in [
        fl!("tui-field-project"),
        fl!("tui-field-due"),
        fl!("tui-subtasks").to_uppercase(),
        fl!("tui-notes-empty"),
    ] {
        assert!(screen.contains(&text), "{text} in:\n{screen}");
    }
    each_size(&mut f.app, |_, _, _| {});
}

pub(super) fn help_rows_fit() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    let screen = render(&mut f.app, 60, 44);
    assert!(screen.contains(&fl!("tui-help-heading")), "{screen}");
    // Narrower than the popup, descriptions wrap instead of being cut.
    let screen = render(&mut f.app, 30, 200);
    assert_help_is_whole(&screen);
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "help");
    });
}

/// Every key and description of the help is on `screen`, a render where the help popup
/// takes the whole width: with the borders, the bullets and the spaces taken out, the rows
/// read as one text, so a description wrapped onto several rows still reads in one piece,
/// with its keys after the part on its first row.
pub(super) fn assert_help_is_whole(screen: &str) {
    let squeeze = |text: &str| -> Vec<char> {
        (text.chars())
            .filter(|c| !c.is_whitespace() && !['│', '•'].contains(c))
            .collect()
    };
    let text: String = squeeze(screen).into_iter().collect();
    for (keys, what) in keymap::help_rows() {
        let (keys_text, what_text) = (squeeze(keys), squeeze(&what));
        let whole = (1..=what_text.len()).any(|cut| {
            let row: String = (what_text[..cut].iter())
                .chain(&keys_text)
                .chain(&what_text[cut..])
                .collect();
            text.contains(&row)
        });
        assert!(whole, "{keys} {what} is cut in:\n{screen}");
    }
}

/// The search of the sidebar: its empty field, with the faint word, and the footer's hint fit
/// the sidebar's column (32 columns, 30 inside, the field one in from its edge), whatever the
/// language.
pub(super) fn sidebar_search_fits() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Char('s')));
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
    let screen = render(&mut f.app, 100, 24);
    let faint = format!("/{}", fl!("tui-hint-search-projects"));
    let field = screen
        .lines()
        .find(|line| line.contains(&faint))
        .unwrap_or_else(|| panic!("{faint} in:\n{screen}"));
    assert!(faint.width() <= 29, "{faint} is wider than the sidebar");
    assert!(field.contains(&format!("│ {faint}")), "{field}");
    let hint = fl!("tui-sidebar-search-hint").replace(" · ", "  ");
    assert!(screen.contains(&hint), "{hint} in:\n{screen}");
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "sidebar search");
    });
}

pub(super) fn pickers_fit() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('m')));
    let screen = render(&mut f.app, 60, 16);
    assert!(
        screen.contains(&fl!("tui-picker-move-hint").replace(" · ", "   ")),
        "{screen}"
    );
    each_size(&mut f.app, |width, _, screen| {
        assert_fits(screen, width, "move");
    });
}

pub(super) fn input_footers_keep_room(typed: &str) {
    for (name, mut f) in input_cases() {
        type_text(&mut f.app, typed);
        assert_input_footer_fits(name, &mut f.app, typed);
    }
    // The search is typed in the header instead.
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('s')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    type_text(&mut f.app, typed);
    assert_search_fits(&mut f.app, typed);
}

/// Every input typed in the footer, open, with its name.
fn input_cases() -> Vec<(&'static str, Fixture)> {
    let open = |keys: &[KeyCode]| {
        let mut f = fixture();
        for code in keys {
            f.app.handle_key(key(*code));
        }
        assert!(matches!(f.app.modal(), Modal::Input(_)), "{keys:?}");
        f
    };
    vec![
        ("add", open(&[KeyCode::Char('a')])),
        ("edit", open(&[KeyCode::Char('e')])),
        ("title", open(&[KeyCode::Right, KeyCode::Char('e')])),
        ("due", open(&[KeyCode::Char('d')])),
        ("notes", open(&[KeyCode::Char('n')])),
        ("rename", open(&[KeyCode::Left, KeyCode::Char('e')])),
        ("subtask", {
            let mut f = in_detail();
            f.app.handle_key(key(KeyCode::Char('a')));
            assert!(matches!(
                f.app.modal(),
                Modal::Input(input) if input.prompt().0 == fl!("tui-prompt-add-subtask")
            ));
            f
        }),
        ("add with labels", with_labels(open(&[KeyCode::Char('a')]))),
        ("subtask with labels", {
            let mut f = in_detail();
            f.app.handle_key(key(KeyCode::Char('a')));
            with_labels(f)
        }),
    ]
}

/// The new-task input of `f`, open, with labels on offer for its toggles.
fn with_labels(mut f: Fixture) -> Fixture {
    let labels = ["bug", "docs", "a-rather-long-label"]
        .map(|name| (name.to_string(), Rgb::new(0xd9, 0x3f, 0x0b), 1));
    f.app.set_add_labels(Some(f.nudo), labels.to_vec());
    assert!(matches!(
        f.app.modal(),
        Modal::Input(input) if input.draft().is_some_and(|d| d.labels.is_some())
    ));
    f
}

/// Each date button writes a single word that `parse_due` reads as the day it names: today,
/// tomorrow, in two days and the next Monday, which is a week ahead on a Monday.
pub(super) fn date_buttons_parse() {
    use crate::tui::app::Chip;
    for (today, monday) in [("2026-10-19", "2026-10-26"), ("2026-10-21", "2026-10-26")] {
        let today = day(today);
        let expected = [
            (Chip::Today, today),
            (Chip::Tomorrow, today + chrono::Days::new(1)),
            (Chip::Plus2d, today + chrono::Days::new(2)),
            (Chip::Monday, day(monday)),
        ];
        for (chip, date) in expected {
            let word = chip.word().expect("a date button has a word");
            assert!(!word.contains(char::is_whitespace), "{word:?}");
            assert_eq!(
                nudo_core::due::parse_due(&word, today).unwrap(),
                date,
                "{word} from {today}"
            );
            let text = crate::tui::shared::at_date::with_date_word("x", &word);
            assert_eq!(
                crate::tui::shared::at_date::split_due(&text, today).unwrap(),
                ("x".to_string(), Some(date))
            );
        }
    }
}

/// The input `name` with `typed` in it fits every size, with or without a slow write
/// shown, and past the narrowest sizes the typed text is on the screen, which means the
/// prompt left room for it.
fn assert_input_footer_fits(name: &str, app: &mut App, typed: &str) {
    // The draft of a new task, or the row of one being edited, is typed in the list, and a
    // subtask's in the detail: wherever it is on the screen.
    let draft = ["add", "edit", "subtask"]
        .iter()
        .any(|kind| name.starts_with(kind));
    // The detail has no room for the draft on a screen that is not tall: the footer keeps its
    // keys.
    let room = if name.starts_with("subtask") { 16 } else { 0 };
    assert_input_fits(name, app, (typed, room), |screen, height| {
        if draft {
            screen.to_string()
        } else {
            last_rows(screen, footer_rows(height)).join("\n")
        }
    });
}

/// The search with `typed` in it fits every size, and past the narrowest sizes the typed
/// text is in the header, where it is typed.
fn assert_search_fits(app: &mut App, typed: &str) {
    assert_input_fits("search", app, (typed, 0), |screen, _| {
        let header = screen.lines().take_while(|l| !l.trim().is_empty());
        header.collect::<Vec<_>>().join("\n")
    });
}

/// The input `name` with `typed` in it fits every size, with or without a slow write
/// shown, and past the narrowest sizes `typed` is in the part of the screen that `part`
/// picks out of it (given its height), on a screen at least `room` rows high.
fn assert_input_fits(
    name: &str,
    app: &mut App,
    (typed, room): (&str, u16),
    part: impl Fn(&str, u16) -> String,
) {
    for slow in [false, true] {
        app.set_slow_write(slow);
        for width in WIDTHS {
            for height in HEIGHTS {
                let screen = render(app, width, height);
                assert_fits(&screen, width, name);
                let shown = part(&screen, height);
                assert!(
                    width < 40 || height < room || shown.contains(typed),
                    "{name} at {width}x{height} (slow write: {slow}):\n{screen}"
                );
            }
        }
    }
}

pub(super) fn delete_question_keeps_its_answer() {
    let f = fixture();
    let mut app = f.app;
    let mut questions = Vec::new();
    for (open, completed) in [(1, 0), (0, 1), (3, 9), (1, 1)] {
        questions.push(asking_project(f.nudo, "nudo", open, completed));
    }
    for (open, completed) in [(0, 0), (1, 0), (0, 1), (3, 9), (1, 1)] {
        questions.push(asking_task(f.today, "due today", open, completed));
    }
    for question in questions {
        app.ask(question);
        for width in WIDTHS {
            for height in HEIGHTS {
                let screen = render(&mut app, width, height);
                assert!(
                    without_band_end(&screen)
                        .last()
                        .is_some_and(|l| l.trim_end().ends_with("y/n")),
                    "{width}x{height}:\n{screen}"
                );
                assert_fits(&screen, width, "delete");
            }
        }
    }
}

/// The dashboard open on `tab`'s digit (`1` to `5`), with the settings and the stages
/// it needs to show something in every tab.
fn dashboard_on(digit: char) -> Fixture {
    let mut f = fixture();
    super::dashboard_factory::configure(&mut f, &super::dashboard_factory::all());
    f.press(KeyCode::Char('p'));
    f.app.set_settings(super::dashboard_settings::snapshot());
    f.press(KeyCode::Char(digit));
    f
}

/// Every tab of the dashboard (Settings, Stats, Labels, Factory and About) draws nothing
/// wider than the terminal at every size, and from 40 columns on the tab bar names the tab
/// shown.
pub(super) fn dashboard_fits() {
    for digit in ['1', '2', '3', '4', '5'] {
        let mut f = dashboard_on(digit);
        let tab = f.app.dashboard().tab().title();
        each_size(&mut f.app, |width, _, screen| {
            assert_fits(screen, width, &format!("dashboard tab {digit}"));
            assert!(
                width < 40 || screen.contains(&tab),
                "{tab} in the tab bar at {width}:\n{screen}"
            );
        });
    }
}

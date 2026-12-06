//! Layout of the German, French, Brazilian Portuguese, Russian, Simplified Chinese and Japanese
//! text. The checks every language shares come from `language_layout_tests!`; see
//! `language.rs` for how they run. German is the longest and Chinese the widest per
//! character, so each has tests of its own.

use unicode_width::UnicodeWidthStr;

use super::language::{each_size, speak};
use super::*;

mod de {
    use super::*;

    language_layout_tests!("de");

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn long_german_words_fit_at_narrow_widths() {
        speak("de");
        let mut f = fixture();
        let screen = render(&mut f.app, 100, 16);
        assert!(screen.contains("⏷ Überfällig"), "{screen}");
        assert!(screen.contains("Hilfe"), "{screen}");
        // The longest compounds still get cut by the layout, never overflow it.
        each_size(&mut f.app, |width, _, screen| {
            for line in screen.lines() {
                assert!(line.width() <= width as usize, "{line}");
            }
        });
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('?')));
        each_size(&mut f.app, |width, _, screen| {
            for line in screen.lines() {
                assert!(line.width() <= width as usize, "{line}");
            }
        });
    }
}

mod fr {

    language_layout_tests!("fr");
}

mod pt_br {

    language_layout_tests!("pt-BR");
}

mod ru {

    language_layout_tests!("ru");
}

/// Checks for languages whose characters take two cells each. The arguments are texts of
/// the language: the inbox, "overdue" and "help" as shown, a long title and the start of
/// it, the title of the add prompt, text for the picker, a backup folder, a cloud folder
/// and its label, and the backup report's "folder" and "kept".
macro_rules! wide_language_tests {
    (
        $lang:expr, inbox: $inbox:expr, overdue: $overdue:expr, help: $help:expr,
        title: $title:expr, title_start: $title_start:expr, new_task: $new_task:expr,
        picker: $picker:expr, dir: $dir:expr, cloud: $cloud:expr, tag: $tag:expr,
        folder: $folder:expr, kept: $kept:expr
    ) => {
        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn wide_characters_are_measured_in_cells() {
            speak($lang);
            let mut f = fixture();
            let screen = render(&mut f.app, 100, 16);
            assert!(screen.contains($inbox), "{screen}");
            assert!(screen.contains($overdue), "{screen}");
            assert!(screen.contains($help), "{screen}");
            for line in screen.lines() {
                assert!(line.width() <= 100, "{line}");
            }
        }

        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn a_wide_title_can_be_added_and_edited() {
            speak($lang);
            let mut f = fixture();
            f.app.handle_key(key(KeyCode::Char('a')));
            type_text(&mut f.app, $title);
            for width in [20, 30, 40, 60] {
                for height in [6, 10, 16] {
                    let screen = render(&mut f.app, width, height);
                    for line in screen.lines() {
                        assert!(line.width() <= width as usize, "{line}");
                    }
                }
            }
            // The cursor is over the typed text, in cells, not in characters.
            let screen = render(&mut f.app, 60, 16);
            assert!(screen.contains($new_task), "{screen}");
            assert!(screen.contains($title_start), "{screen}");
        }

        /// Labels are two cells per character: every value of the detail starts in the same column.
        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn detail_values_start_in_one_column() {
            speak($lang);
            let mut f = fixture();
            select(&mut f.app, f.today);
            f.app.handle_key(key(KeyCode::Right));
            let screen = render(&mut f.app, 100, 24);
            let mut starts = Vec::new();
            // The footer is no pane: its hints can fall right where the pane would start.
            for line in screen.lines().filter(|l| l.contains('│')) {
                // Skip the sidebar, then the pane's border.
                let mut cells = 0;
                let pane: String = line
                    .chars()
                    .skip_while(|c| {
                        let skip = cells < view::SIDEBAR_WIDTH as usize;
                        cells += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
                        skip
                    })
                    .collect();
                let pane = pane.trim_start_matches(['│', '▌', ' ']);
                for label in [
                    fl!("tui-field-project"),
                    fl!("tui-field-due"),
                    fl!("tui-field-created"),
                ] {
                    if let Some(rest) = pane.strip_prefix(label.as_str()) {
                        let gap = rest.len() - rest.trim_start().len();
                        starts.push((label.clone(), label.width() + gap));
                    }
                }
            }
            assert!(starts.len() >= 2, "{screen}");
            assert!(
                starts
                    .iter()
                    .all(|(_, start)| *start == view::detail::LABEL_WIDTH + 1),
                "{starts:?}\n{screen}"
            );
        }

        /// The picker's cursor is after the typed wide text, in cells.
        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_picker_cursor_follows_wide_text() {
            speak($lang);
            let mut f = fixture();
            f.app.handle_key(key(KeyCode::Char('g')));
            let at = |app: &mut App| {
                let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
                draw(&mut terminal, app);
                terminal.get_cursor_position().unwrap().x
            };
            let before = at(&mut f.app);
            type_text(&mut f.app, $picker);
            assert_eq!(
                at(&mut f.app),
                before + u16::try_from(UnicodeWidthStr::width($picker)).unwrap()
            );
        }

        /// The backup report's labels are two cells per character: its values still line up.
        #[test]
        #[ignore = "run by run_in_child, in a process that speaks the language"]
        fn the_backup_report_aligns_wide_labels() {
            use nudo_core::backup::BackupStatus;

            speak($lang);
            let status = BackupStatus {
                enabled: true,
                dir: Some($dir.into()),
                keep: 10,
                days: 30,
                delay_secs: 60,
                count: 3,
                latest: None,
                pending: false,
                last_error: None,
                search_index_rebuilt_at: None,
            };
            let folders = vec![crate::cloud::CloudFolder {
                path: $cloud.into(),
                label: $tag.into(),
            }];
            let report = crate::commands::backup::BackupReport {
                snapshot: None,
                status,
                synced: Some(false),
                cloud_folders: folders,
                local_paths: false,
            };
            let report = crate::output::backup_report(&report, &crate::output::Style::plain());
            let column = |label: &str, value: &str| {
                let line = report.lines().find(|l| l.starts_with(label)).unwrap();
                UnicodeWidthStr::width(&line[..line.find(value).unwrap()])
            };
            assert_eq!(column($folder, $dir), column($kept, "3（"));
            let rows: Vec<&str> = report.lines().filter(|l| l.ends_with($tag)).collect();
            assert_eq!(rows.len(), 1, "{report}");
        }
    };
}

mod zh_hans {
    use super::*;

    language_layout_tests!("zh-Hans");
    wide_language_tests!(
        "zh-Hans", inbox: "收件箱", overdue: "已逾期", help: "帮助",
        title: "写一份很长很长很长的周报", title_start: "写一份很长", new_task: "新任务",
        picker: "项目", dir: "/备份/nudo", cloud: "/云盘", tag: "标签",
        folder: "文件夹", kept: "保留"
    );
}

mod ja {
    use super::*;

    language_layout_tests!("ja");
    wide_language_tests!(
        "ja", inbox: "受信箱", overdue: "期限切れ", help: "ヘルプ",
        title: "長い長い長い週報を書く", title_start: "長い長い長い", new_task: "新しいタスク",
        picker: "プロジェクト", dir: "/バックアップ/nudo", cloud: "/クラウド", tag: "ラベル",
        folder: "フォルダ", kept: "保持"
    );
}

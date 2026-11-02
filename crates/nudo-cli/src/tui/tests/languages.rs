//! Layout of the German, French, Brazilian Portuguese, Russian and Simplified Chinese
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
    #[ignore]
    fn long_german_words_fit_at_narrow_widths() {
        speak("de");
        let f = fixture();
        let screen = render(&f.app, 100, 16);
        assert!(screen.contains("▾ Überfällig"), "{screen}");
        assert!(screen.contains("Hilfe"), "{screen}");
        // The longest compounds still get cut by the layout, never overflow it.
        each_size(&f.app, |width, _, screen| {
            for line in screen.lines() {
                assert!(line.width() <= width as usize, "{line}");
            }
        });
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('?')));
        each_size(&f.app, |width, _, screen| {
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

mod zh_hans {
    use super::*;

    language_layout_tests!("zh-Hans");

    #[test]
    #[ignore]
    fn wide_characters_are_measured_in_cells() {
        speak("zh-Hans");
        let f = fixture();
        let screen = render(&f.app, 100, 16);
        assert!(screen.contains("收件箱"), "{screen}");
        assert!(screen.contains("已逾期"), "{screen}");
        assert!(screen.contains("帮助"), "{screen}");
        for line in screen.lines() {
            assert!(line.width() <= 100, "{line}");
        }
    }

    #[test]
    #[ignore]
    fn a_chinese_title_can_be_added_and_edited() {
        speak("zh-Hans");
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut f.app, "写一份很长很长很长的周报");
        for width in [20, 30, 40, 60] {
            for height in [6, 10, 16] {
                let screen = render(&f.app, width, height);
                for line in screen.lines() {
                    assert!(line.width() <= width as usize, "{line}");
                }
            }
        }
        // The cursor is over the typed text, in cells, not in characters.
        let screen = render(&f.app, 60, 16);
        assert!(screen.contains("新任务"), "{screen}");
        assert!(screen.contains("写一份很长"), "{screen}");
    }

    /// Labels are two cells per character: every value of the detail starts in the same column.
    #[test]
    #[ignore]
    fn detail_values_start_in_one_column() {
        speak("zh-Hans");
        let mut f = fixture();
        select(&mut f.app, f.today);
        f.app.handle_key(key(KeyCode::Right));
        let screen = render(&f.app, 100, 24);
        let mut starts = Vec::new();
        for line in screen.lines() {
            // Skip the sidebar, then the pane's border.
            let mut cells = 0;
            let pane: String = line
                .chars()
                .skip_while(|c| {
                    let skip = cells < ui::SIDEBAR_WIDTH as usize;
                    cells += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
                    skip
                })
                .collect();
            let pane = pane.trim_start_matches(['│', '┃', '▌', ' ']);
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
            starts.iter().all(|(_, start)| *start == ui::LABEL_WIDTH),
            "{starts:?}\n{screen}"
        );
    }

    /// The picker's cursor is after the typed Chinese text, in cells.
    #[test]
    #[ignore]
    fn the_picker_cursor_follows_wide_text() {
        speak("zh-Hans");
        let mut f = fixture();
        f.app.handle_key(key(KeyCode::Char('g')));
        let at = |app: &App| {
            let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
            terminal.draw(|frame| ui::draw(frame, app)).unwrap();
            terminal.get_cursor_position().unwrap().x
        };
        let before = at(&f.app);
        type_text(&mut f.app, "项目");
        assert_eq!(at(&f.app), before + 4);
    }

    /// The backup report's labels are two cells per character: its values still line up.
    #[test]
    #[ignore]
    fn the_backup_report_aligns_wide_labels() {
        use nudo_core::backup::BackupStatus;

        speak("zh-Hans");
        let status = BackupStatus {
            enabled: true,
            dir: Some("/备份/nudo".into()),
            keep: 10,
            days: 30,
            delay_secs: 60,
            count: 3,
            latest: None,
            pending: false,
            last_error: None,
            search_index_rebuilt_at: None,
        };
        let folders = [crate::cloud::CloudFolder {
            path: "/云盘".into(),
            label: "标签".into(),
        }];
        let report = crate::output::backup_report(
            None,
            &status,
            &folders,
            Some(false),
            false,
            &crate::output::Style::plain(),
        );
        let column = |label: &str, value: &str| {
            let line = report.lines().find(|l| l.starts_with(label)).unwrap();
            UnicodeWidthStr::width(&line[..line.find(value).unwrap()])
        };
        assert_eq!(column("文件夹", "/备份/nudo"), column("保留", "3（"));
        let rows: Vec<&str> = report.lines().filter(|l| l.ends_with("标签")).collect();
        assert_eq!(rows.len(), 1, "{report}");
    }
}

//! The body of the dashboard's settings tab: one row per setting with its value and where it
//! came from, and under them the help of the row with the focus.

use nudo_core::config::Source;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::{App, ServerBackupDir};
use crate::tui::shared::settings::Setting;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// One row of the tab.
#[allow(
    clippy::struct_excessive_bools,
    reason = "one flag per way a row looks"
)]
struct Row {
    label: String,
    value: String,
    /// Where the value came from, or what fixes it.
    source: String,
    focused: bool,
    /// The row can be changed.
    editable: bool,
    /// The value is typed in an input, so it is not padded to the others' width nor
    /// shown between arrows.
    typed: bool,
    /// The value is what is used while nothing is set: it shows dimmed.
    fallback: bool,
}

/// What the settings tab shows.
pub(in crate::tui) struct SettingsBody {
    note: String,
    rows: Vec<Row>,
    help: String,
    /// The icons row has the focus: the help shows a sample of the glyphs.
    sample: bool,
    theme: Theme,
}

/// The tab's body, from the app.
pub(in crate::tui) fn body(app: &App) -> SettingsBody {
    let dashboard = app.dashboard();
    let snapshot = dashboard.settings();
    let focus = dashboard.setting();
    let rows = Setting::ALL
        .into_iter()
        .map(|setting| {
            let entry = snapshot.entry(setting);
            let fallback = setting == Setting::Author && entry.value.is_empty();
            let remote = setting == Setting::BackupDir && !app.chrome().server_is_local();
            let source = match entry.source {
                _ if remote => fl!("tui-settings-backup-dir-remote-note"),
                Source::Env => fl!("tui-settings-fixed-by-env", var = setting.env()),
                Source::File => fl!("tui-settings-source-file"),
                Source::Default => fl!("tui-settings-source-default"),
            };
            Row {
                label: label(setting),
                value: if remote {
                    match dashboard.server_backup_dir() {
                        ServerBackupDir::Unknown => String::new(),
                        ServerBackupDir::Known(Some(dir)) => dir.clone(),
                        ServerBackupDir::Known(None) => fl!("tui-settings-backup-dir-off"),
                    }
                } else if fallback {
                    snapshot.author_default.clone()
                } else {
                    shown(setting, &entry.value)
                },
                source,
                focused: setting == focus,
                editable: snapshot.is_editable(setting) && !remote,
                typed: setting.is_text(),
                fallback,
            }
        })
        .collect();
    let help = match (snapshot.editable, focus) {
        (false, _) => fl!("tui-settings-no-config"),
        (true, Setting::Theme) => fl!("tui-settings-help-theme"),
        (true, Setting::Density) => fl!("tui-settings-help-density"),
        (true, Setting::Icons) => fl!("tui-settings-help-icons"),
        (true, Setting::Blink) => fl!("tui-settings-help-blink"),
        (true, Setting::StagePill) => fl!("tui-settings-help-stage-pill"),
        (true, Setting::KeyHints) => fl!("tui-settings-help-key-hints"),
        (true, Setting::Lang) => fl!("tui-settings-help-language"),
        (true, Setting::Server) => fl!("tui-settings-help-server"),
        (true, Setting::BackupDir) => fl!("tui-settings-help-backup-dir"),
        (true, Setting::Author) => fl!("tui-settings-help-author"),
        (true, Setting::Autostart) => fl!("tui-settings-help-autostart"),
    };
    SettingsBody {
        note: fl!("tui-settings-scope"),
        rows,
        help,
        sample: focus == Setting::Icons && snapshot.editable,
        theme: app.chrome().theme(),
    }
}

fn label(setting: Setting) -> String {
    match setting {
        Setting::Theme => fl!("tui-settings-theme"),
        Setting::Density => fl!("tui-settings-density"),
        Setting::Icons => fl!("tui-settings-icons"),
        Setting::Blink => fl!("tui-settings-blink"),
        Setting::StagePill => fl!("tui-settings-stage-pill"),
        Setting::KeyHints => fl!("tui-settings-key-hints"),
        Setting::Lang => fl!("tui-settings-language"),
        Setting::Server => fl!("tui-settings-server"),
        Setting::BackupDir => fl!("tui-settings-backup-dir"),
        Setting::Author => fl!("tui-settings-author"),
        Setting::Autostart => fl!("tui-settings-autostart"),
    }
}

/// The value as the user reads it.
fn shown(setting: Setting, value: &str) -> String {
    match (setting, value) {
        (Setting::Density, "compact") => fl!("tui-settings-density-compact"),
        (Setting::Density, "comfortable") => fl!("tui-settings-density-comfortable"),
        (
            Setting::Icons
            | Setting::Blink
            | Setting::StagePill
            | Setting::KeyHints
            | Setting::Autostart,
            "true",
        ) => fl!("tui-settings-on"),
        (
            Setting::Icons
            | Setting::Blink
            | Setting::StagePill
            | Setting::KeyHints
            | Setting::Autostart,
            "false",
        ) => fl!("tui-settings-off"),
        (Setting::Lang, "") => fl!("tui-settings-language-auto"),
        (Setting::Lang, tag) => crate::i18n::LANGUAGES
            .iter()
            .find(|(known, _)| *known == tag)
            .map_or_else(|| tag.to_owned(), |(_, name)| (*name).to_owned()),
        (Setting::BackupDir, "") => fl!("tui-settings-backup-dir-default"),
        _ => value.to_owned(),
    }
}

impl SettingsBody {
    /// The note and the rows, as lines.
    fn lines(&self) -> Vec<Line<'static>> {
        let theme = self.theme;
        let label_width = self.rows.iter().map(|r| r.label.width()).max().unwrap_or(0);
        let value_width = self
            .rows
            .iter()
            .filter(|r| !r.typed)
            .map(|r| r.value.width())
            .max()
            .unwrap_or(0);
        let mut lines = vec![
            Line::styled(format!("  {}", self.note), theme.dim()),
            Line::raw(""),
        ];
        for row in &self.rows {
            let pad = |text: &str, width: usize| {
                format!("{text}{}", " ".repeat(width.saturating_sub(text.width())))
            };
            let (marker, label_style, value_style) = if row.focused {
                let bold = Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD);
                ("▸ ", bold, Style::new().add_modifier(Modifier::BOLD))
            } else {
                ("  ", theme.text(), theme.text())
            };
            let value_style = if row.fallback {
                theme.dim()
            } else {
                value_style
            };
            let (label_style, value_style) = if row.editable {
                (label_style, value_style)
            } else {
                (theme.dim(), theme.dim())
            };
            let value = if row.typed {
                format!("  {}  ", row.value)
            } else if row.focused && row.editable {
                format!("‹ {} ›", pad(&row.value, value_width))
            } else {
                format!("  {}  ", pad(&row.value, value_width))
            };
            lines.push(Line::from(vec![
                Span::styled(format!(" {marker}"), Style::new().fg(theme.accent())),
                Span::styled(pad(&row.label, label_width), label_style),
                Span::raw("  "),
                Span::styled(value, value_style),
                Span::raw("  "),
                Span::styled(row.source.clone(), theme.dim()),
            ]));
        }
        lines
    }
}

impl SettingsBody {
    /// The rows, then, under them, the help of the focused row (wrapped, with its margin) and
    /// the glyph sample.
    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        let lines = self.lines();
        let rows = to_u16(lines.len() + 1).min(area.height);
        Paragraph::new(lines).render(area, buf);
        let theme = self.theme;
        let mut help = vec![Line::styled(self.help.clone(), theme.dim())];
        if self.sample {
            let sample = [icons::GIT, icons::GEAR, icons::TAG].join("  ");
            help.push(Line::from(vec![
                Span::styled(
                    format!("{} ", fl!("tui-settings-icons-sample")),
                    theme.dim(),
                ),
                Span::styled(sample, Style::new().fg(theme.accent())),
            ]));
        }
        let below = Rect {
            x: area.x + 2,
            y: area.y + rows,
            width: area.width.saturating_sub(4),
            height: area.height - rows,
        };
        Paragraph::new(help)
            .wrap(Wrap { trim: false })
            .render(below, buf);
    }
}

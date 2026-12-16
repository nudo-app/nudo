//! The body of the dashboard's settings tab: one row per setting with its value and where it
//! came from, and under them the help of the row with the focus.

use nudo_core::config::Source;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::App;
use crate::tui::shared::settings::{Setting, Snapshot};
use crate::tui::shared::text::{to_u16, wrap_count_hanging};
use crate::tui::shared::theme::{Theme, Unpainted};
use crate::tui::view::dashboard::theme_preview::{self, Look, ThemePreview};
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
    /// The row has no effect now, as backups are off, though it can be changed.
    idle: bool,
    /// The value is typed in an input, so it is not padded to the others' width nor
    /// shown between arrows.
    typed: bool,
    /// Though typed, the arrows switch it, so they show while it has the focus: the server,
    /// local or remote.
    toggles: bool,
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
    /// The theme row has the focus: a sample of the theme shows under the help.
    preview: Option<ThemePreview>,
}

/// The tab's body, from the app.
pub(in crate::tui) fn body(app: &App) -> SettingsBody {
    let dashboard = app.dashboard();
    let snapshot = dashboard.settings();
    let focus = dashboard.setting();
    let backups_on = backups_on(app);
    let rows = (dashboard.setting_rows().into_iter())
        .map(|setting| row(app, setting, backups_on))
        .collect();
    let help = match (snapshot.editable, focus) {
        (false, _) => fl!("tui-settings-no-config"),
        (true, Setting::Theme) => fl!("tui-settings-help-theme"),
        (true, Setting::Background) => fl!("tui-settings-help-background"),
        (true, Setting::Density) => fl!("tui-settings-help-density"),
        (true, Setting::Icons) => fl!("tui-settings-help-icons"),
        (true, Setting::KeyHints) => fl!("tui-settings-help-key-hints"),
        (true, Setting::TopMargin) => fl!("tui-settings-help-top-margin"),
        (true, Setting::Lang) => fl!("tui-settings-help-language"),
        (true, Setting::Server) => fl!("tui-settings-help-server"),
        (true, Setting::BackupEnabled) => fl!("tui-settings-help-backup-enabled"),
        (true, Setting::BackupDir) => fl!("tui-settings-help-backup-dir"),
        (true, Setting::BackupKeep) => fl!("tui-settings-help-backup-keep"),
        (true, Setting::BackupDays) => fl!("tui-settings-help-backup-days"),
        (true, Setting::BackupDelay) => fl!("tui-settings-help-backup-delay"),
        (true, Setting::Author) => fl!("tui-settings-help-author"),
        (true, Setting::Autostart) => fl!("tui-settings-help-autostart"),
    };
    SettingsBody {
        note: fl!("tui-settings-scope"),
        rows,
        help,
        sample: focus == Setting::Icons && snapshot.editable,
        theme: app.chrome().theme(),
        preview: (focus == Setting::Theme && snapshot.editable).then(|| {
            theme_preview::preview(Look {
                today: app.today(),
                theme: app.chrome().theme(),
                icons: app.chrome().icons(),
                density: app.chrome().density(),
            })
        }),
    }
}

/// Whether the local nudod takes backups. The backup rows show only with a local server.
fn backups_on(app: &App) -> bool {
    app.dashboard().settings().backup_enabled.value != "false"
}

/// The row of `setting`.
fn row(app: &App, setting: Setting, backups_on: bool) -> Row {
    let dashboard = app.dashboard();
    let snapshot = dashboard.settings();
    let entry = snapshot.entry(setting);
    let unpainted = unpainted_note(app, setting, &entry.value);
    let idle = (!backups_on && is_backup_detail(setting)) || unpainted.is_some();
    let mut source = match entry.source {
        _ if !backups_on && is_backup_detail(setting) => fl!("tui-settings-backup-off-note"),
        _ if idle => unpainted.unwrap_or_default(),
        Source::Env => fl!("tui-settings-fixed-by-env", var = setting.env()),
        // Where an ordinary value comes from says nothing worth the room.
        Source::File | Source::Default => String::new(),
    };
    let mut fallback = setting == Setting::Author && entry.value.is_empty();
    let value = if fallback {
        snapshot.author_default.clone()
    } else if setting == Setting::Server {
        let (value, note) = server_value(app);
        fallback = dashboard.server_place() != snapshot.active_server_place();
        if let Some(note) = note {
            source = note;
        }
        value
    } else {
        shown(setting, &entry.value, snapshot)
    };
    Row {
        label: label(setting),
        value,
        source,
        focused: setting == dashboard.setting(),
        editable: snapshot.is_editable(setting),
        idle,
        typed: setting.is_text(),
        toggles: setting == Setting::Server,
        fallback,
    }
}

/// The note of the Background row when it asks for the theme's background and the theme is
/// drawn on the terminal's: why (ADR 0133).
fn unpainted_note(app: &App, setting: Setting, value: &str) -> Option<String> {
    if setting != Setting::Background || value != "theme" {
        return None;
    }
    app.chrome().theme().unpainted().map(|why| match why {
        Unpainted::NoTruecolor => fl!("tui-settings-background-no-truecolor-note"),
        Unpainted::NoOwn => fl!("tui-settings-background-no-own-note"),
    })
}

/// What the Server row shows for the choice under its cursor: Local, or a remote server, with
/// its place among the choices when there are several remote ones, and the note about it
/// when it has no token or is not in use.
fn server_value(app: &App) -> (String, Option<String>) {
    let dashboard = app.dashboard();
    let snapshot = dashboard.settings();
    let remote = dashboard.server_under_cursor();
    let mut value = remote.map_or_else(|| fl!("tui-settings-server-local"), |r| r.url.clone());
    if snapshot.remotes.len() > 1 {
        let place = dashboard.server_place() + 1;
        value = format!("{value}  {place}/{}", snapshot.remotes.len() + 1);
    }
    // One note, as the row has little room: no token says more than not being in use.
    let note = if remote.is_some_and(|r| !r.paired) {
        Some(fl!("tui-settings-server-not-paired"))
    } else if dashboard.server_place() != snapshot.active_server_place() {
        Some(fl!("tui-settings-server-not-in-use"))
    } else {
        None
    };
    (value, note)
}

fn label(setting: Setting) -> String {
    match setting {
        Setting::Theme => fl!("tui-settings-theme"),
        Setting::Background => fl!("tui-settings-background"),
        Setting::Density => fl!("tui-settings-density"),
        Setting::Icons => fl!("tui-settings-icons"),
        Setting::KeyHints => fl!("tui-settings-key-hints"),
        Setting::TopMargin => fl!("tui-settings-top-margin"),
        Setting::Lang => fl!("tui-settings-language"),
        Setting::Server => fl!("tui-settings-server"),
        Setting::BackupEnabled => fl!("tui-settings-backup-enabled"),
        Setting::BackupDir => fl!("tui-settings-backup-dir"),
        Setting::BackupKeep => fl!("tui-settings-backup-keep"),
        Setting::BackupDays => fl!("tui-settings-backup-days"),
        Setting::BackupDelay => fl!("tui-settings-backup-delay"),
        Setting::Author => fl!("tui-settings-author"),
        Setting::Autostart => fl!("tui-settings-autostart"),
    }
}

/// The rows that mean nothing while backups are off.
fn is_backup_detail(setting: Setting) -> bool {
    matches!(
        setting,
        Setting::BackupKeep | Setting::BackupDays | Setting::BackupDelay
    )
}

/// The value as the user reads it.
fn shown(setting: Setting, value: &str, snapshot: &Snapshot) -> String {
    match (setting, value) {
        (Setting::Background, "terminal") => fl!("tui-settings-background-terminal"),
        (Setting::Background, "theme") => fl!("tui-settings-background-theme"),
        (Setting::Density, "compact") => fl!("tui-settings-density-compact"),
        (Setting::Density, "comfortable") => fl!("tui-settings-density-comfortable"),
        (
            Setting::Icons
            | Setting::KeyHints
            | Setting::TopMargin
            | Setting::BackupEnabled
            | Setting::Autostart,
            "true",
        ) => fl!("tui-settings-on"),
        (
            Setting::Icons
            | Setting::KeyHints
            | Setting::TopMargin
            | Setting::BackupEnabled
            | Setting::Autostart,
            "false",
        ) => fl!("tui-settings-off"),
        (Setting::Icons, "") => fl!(
            "tui-settings-icons-auto",
            value = if snapshot.icons_detected {
                fl!("tui-settings-on")
            } else {
                fl!("tui-settings-off")
            }
        ),
        (Setting::TopMargin, "") => fl!(
            "tui-settings-top-margin-auto",
            value = if snapshot.top_margin_detected {
                fl!("tui-settings-on")
            } else {
                fl!("tui-settings-off")
            }
        ),
        (Setting::Lang, "") => fl!("tui-settings-language-auto"),
        (Setting::Lang, tag) => crate::i18n::LANGUAGES
            .iter()
            .find(|(known, _)| *known == tag)
            .map_or_else(|| tag.to_owned(), |(_, name)| (*name).to_owned()),
        (Setting::BackupDir, "") => fl!("tui-settings-backup-dir-default"),
        _ => value.to_owned(),
    }
}

impl Row {
    /// The styles of the label and of the value: bold when focused, dim when the row cannot
    /// be changed, has no effect now or shows what is used while nothing is set.
    fn styles(&self, theme: Theme) -> (Style, Style) {
        let (label, value) = if self.focused {
            let bold = Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD);
            (bold, Style::new().add_modifier(Modifier::BOLD))
        } else {
            (theme.text(), theme.text())
        };
        let value = if self.fallback { theme.dim() } else { value };
        if self.editable && !self.idle {
            (label, value)
        } else {
            (theme.dim(), theme.dim())
        }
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
            let marker = if row.focused { "▸ " } else { "  " };
            let (label_style, value_style) = row.styles(theme);
            let value = if row.typed && !(row.toggles && row.focused && row.editable) {
                format!("  {}  ", row.value)
            } else if row.typed {
                format!("‹ {} ›", row.value)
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
    /// How the body is laid out in `area`: the rows the settings take, the help under
    /// them, how many rows the help takes, and where the sample goes, if there is room.
    fn layout(&self, area: Rect, help: &[Line<'_>]) -> (u16, Rect, Option<Rect>) {
        let lines = self.lines();
        let rows = to_u16(lines.len() + 1).min(area.height);
        let below = Rect {
            x: area.x + 2,
            y: area.y + rows,
            width: area.width.saturating_sub(4),
            height: area.height - rows,
        };
        let width = usize::from(below.width);
        let used: usize = help
            .iter()
            .map(|line| wrap_count_hanging(&line.to_string(), width, width).0.max(1))
            .sum();
        let top = to_u16(used + 1).min(below.height);
        let sample = Rect {
            x: area.x,
            y: below.y + top,
            width: area.width,
            height: below.height - top,
        };
        (rows, below, self.preview.is_some().then_some(sample))
    }

    /// The lines of the help of the row with the focus.
    fn help_lines(&self) -> Vec<Line<'static>> {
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
        help
    }

    /// Where the sample of the theme is drawn when the body is drawn in `area`.
    pub(in crate::tui) fn preview_area(&self, area: Rect) -> Option<Rect> {
        self.layout(area, &self.help_lines()).2
    }

    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        let lines = self.lines();
        Paragraph::new(lines).render(area, buf);
        let help = self.help_lines();
        let (_, below, sample) = self.layout(area, &help);
        Paragraph::new(help)
            .wrap(Wrap { trim: false })
            .render(below, buf);
        if let (Some(preview), Some(sample)) = (&self.preview, sample) {
            preview.render(sample, buf);
        }
    }
}

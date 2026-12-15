//! The notices on the right of the header: the server's API level and a newer version of
//! nudo (ADR 0161). They take whatever room is left, so they never decide the layout.

use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::shared::theme::Theme;
use crate::tui::shared::update::Notice;
use crate::tui::view::icons;

/// The notices of the header, each as the spans it may take, widest first.
pub(super) struct News {
    pieces: Vec<Vec<Span<'static>>>,
}

impl News {
    /// The server's `warning`, if any, then the notice of a newer version, if any.
    pub(super) fn new(
        warning: Option<Span<'static>>,
        update: Option<&Notice>,
        icons: bool,
        theme: Theme,
    ) -> Self {
        let mut pieces: Vec<Vec<Span<'static>>> = warning.into_iter().map(|w| vec![w]).collect();
        pieces.extend(update.map(|notice| variants(notice, icons, theme)));
        Self { pieces }
    }

    /// What fits of the notices, in order, when `taken` columns of `width` are already
    /// used: each takes the widest of its forms that still fits, and none that does not.
    /// Takes them: a second call gives nothing.
    pub(super) fn take_fitting(&mut self, taken: usize, width: usize) -> Vec<Span<'static>> {
        let mut used = taken;
        let mut fitting = Vec::new();
        for forms in std::mem::take(&mut self.pieces) {
            if let Some(form) = forms.into_iter().find(|form| used + form.width() <= width) {
                used += form.width();
                fitting.push(form);
            }
        }
        fitting
    }
}

/// The notice of a newer version: the version with the command that updates it, and, for
/// a narrow header, the version alone.
fn variants(notice: &Notice, icons: bool, theme: Theme) -> Vec<Span<'static>> {
    let mark = if icons { icons::UPDATE } else { "↑" };
    let style = Style::new().fg(theme.accent());
    let version = &notice.version;
    [
        fl!(
            "tui-update-available-command",
            version = version.as_str(),
            command = notice.command.as_str()
        ),
        fl!("tui-update-available", version = version.as_str()),
    ]
    .into_iter()
    .map(|text| Span::styled(format!("{mark} {text} "), style))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice() -> Notice {
        Notice {
            version: "0.3.0".into(),
            command: "brew upgrade nudo".into(),
        }
    }

    fn texts(spans: &[Span<'static>]) -> Vec<String> {
        spans.iter().map(|s| s.content.to_string()).collect()
    }

    fn no_text() -> Vec<String> {
        Vec::new()
    }

    fn news(warning: Option<&str>) -> News {
        let warning = warning.map(|text| Span::raw(text.to_owned()));
        News::new(warning, Some(&notice()), false, Theme::default())
    }

    #[test]
    fn with_room_the_notice_names_the_version_and_the_command() {
        let spans = news(None).take_fitting(10, 200);
        assert_eq!(texts(&spans), ["↑ v0.3.0 available: brew upgrade nudo "]);
    }

    #[test]
    fn short_of_room_it_names_only_the_version() {
        let spans = news(None).take_fitting(10, 30);
        assert_eq!(texts(&spans), ["↑ v0.3.0 available "]);
    }

    #[test]
    fn with_no_room_at_all_it_says_nothing() {
        assert_eq!(texts(&news(None).take_fitting(10, 20)), no_text());
    }

    #[test]
    fn the_warning_goes_first_and_takes_its_room_before_the_notice() {
        let spans = news(Some("⚠ server outdated ")).take_fitting(0, 40);
        assert_eq!(texts(&spans), ["⚠ server outdated ", "↑ v0.3.0 available "]);
        let spans = news(Some("⚠ server outdated ")).take_fitting(0, 30);
        assert_eq!(texts(&spans), ["⚠ server outdated "]);
    }

    #[test]
    fn what_was_taken_is_not_taken_again() {
        let mut news = news(None);
        assert_eq!(texts(&news.take_fitting(0, 200)).len(), 1);
        assert_eq!(texts(&news.take_fitting(0, 200)), no_text());
    }

    #[test]
    fn icons_replace_the_arrow() {
        let with = News::new(None, Some(&notice()), true, Theme::default());
        let spans = {
            let mut with = with;
            with.take_fitting(0, 200)
        };
        assert!(spans[0].content.starts_with(icons::UPDATE));
    }
}

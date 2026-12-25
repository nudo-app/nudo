//! The notices on the right of the header: the server's API level, the pending invitations
//! and a newer version of nudo (ADR 0161). They take whatever room is left, so they never
//! decide the layout.

use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::theme::Theme;
use crate::tui::shared::update::{Notice, NoticeKind};
use crate::tui::view::icons;

/// The notices of the header, each a span with what a click on it does.
pub(super) struct News {
    pieces: Vec<(Span<'static>, HeaderButton)>,
}

impl News {
    /// The server's `warning`, if any, then how many `invitations` are pending, if any, then
    /// the notice of a newer version, if any.
    pub(super) fn new(
        warning: Option<Span<'static>>,
        invitations: usize,
        update: Option<&Notice>,
        icons: bool,
        theme: Theme,
    ) -> Self {
        let mut pieces: Vec<_> = warning
            .map(|span| (span, HeaderButton::Versions))
            .into_iter()
            .collect();
        if invitations > 0 {
            let mark = if icons { icons::INVITATION } else { "✉" };
            let text = format!("{mark} {invitations} ");
            let span = Span::styled(text, Style::new().fg(theme.accent()));
            pieces.push((span, HeaderButton::Invitations));
        }
        pieces.extend(
            update.map(|notice| (notice_span(notice, icons, theme), HeaderButton::Versions)),
        );
        Self { pieces }
    }

    /// What fits of the notices, in order, when `taken` columns of `width` are already
    /// used: each is taken if it still fits, and none that does not.
    /// Takes them: a second call gives nothing.
    pub(super) fn take_fitting(
        &mut self,
        taken: usize,
        width: usize,
    ) -> Vec<(Span<'static>, HeaderButton)> {
        let mut used = taken;
        let mut fitting = Vec::new();
        for piece in std::mem::take(&mut self.pieces) {
            if used + piece.0.width() <= width {
                used += piece.0.width();
                fitting.push(piece);
            }
        }
        fitting
    }
}

/// The notice of a newer version: the arrow and the version alone. What to run is in the
/// versions dialog it opens. When that version is already installed, the arrow
/// goes round: all that is left is to start nudo again (ADR 0167).
fn notice_span(notice: &Notice, icons: bool, theme: Theme) -> Span<'static> {
    let version = notice.version.as_str();
    let (mark, text) = match notice.kind {
        NoticeKind::Newer => (
            if icons { icons::UPDATE } else { "↑" },
            fl!("tui-update-available", version = version),
        ),
        NoticeKind::Installed => (
            if icons { icons::RELAUNCH } else { "↻" },
            fl!("tui-update-installed", version = version),
        ),
    };
    Span::styled(format!("{mark} {text} "), Style::new().fg(theme.accent()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice() -> Notice {
        Notice {
            version: "0.3.0".into(),
            kind: NoticeKind::Newer,
        }
    }

    fn texts(spans: &[(Span<'static>, HeaderButton)]) -> Vec<String> {
        spans.iter().map(|(s, _)| s.content.to_string()).collect()
    }

    fn no_text() -> Vec<String> {
        Vec::new()
    }

    fn news(warning: Option<&str>) -> News {
        let warning = warning.map(|text| Span::raw(text.to_owned()));
        News::new(warning, 0, Some(&notice()), false, Theme::default())
    }

    #[test]
    fn the_notice_names_only_the_version() {
        let spans = news(None).take_fitting(10, 200);
        assert_eq!(texts(&spans), ["↑ v0.3.0 "]);
    }

    #[test]
    fn with_no_room_at_all_it_says_nothing() {
        assert_eq!(texts(&news(None).take_fitting(10, 15)), no_text());
    }

    #[test]
    fn the_warning_goes_first_and_takes_its_room_before_the_notice() {
        let spans = news(Some("⚠ server outdated ")).take_fitting(0, 40);
        assert_eq!(texts(&spans), ["⚠ server outdated ", "↑ v0.3.0 "]);
        let spans = news(Some("⚠ server outdated ")).take_fitting(0, 25);
        assert_eq!(texts(&spans), ["⚠ server outdated "]);
    }

    #[test]
    fn what_was_taken_is_not_taken_again() {
        let mut news = news(None);
        assert_eq!(texts(&news.take_fitting(0, 200)).len(), 1);
        assert_eq!(texts(&news.take_fitting(0, 200)), no_text());
    }

    #[test]
    fn an_installed_version_has_an_arrow_that_goes_round() {
        let installed = Notice {
            kind: NoticeKind::Installed,
            ..notice()
        };
        let mut plain = News::new(None, 0, Some(&installed), false, Theme::default());
        assert_eq!(texts(&plain.take_fitting(0, 200)), ["↻ v0.3.0 "]);
        let mut icons = News::new(None, 0, Some(&installed), true, Theme::default());
        assert!(
            icons.take_fitting(0, 200)[0]
                .0
                .content
                .starts_with(icons::RELAUNCH)
        );
    }

    #[test]
    fn icons_replace_the_arrow() {
        let with = News::new(None, 0, Some(&notice()), true, Theme::default());
        let spans = {
            let mut with = with;
            with.take_fitting(0, 200)
        };
        assert!(spans[0].0.content.starts_with(icons::UPDATE));
    }

    #[test]
    fn invitations_go_between_the_warning_and_the_version_and_open_their_popup() {
        let warning = Some(Span::raw("⚠ old "));
        let mut all = News::new(warning, 2, Some(&notice()), false, Theme::default());
        let spans = all.take_fitting(0, 200);
        assert_eq!(texts(&spans), ["⚠ old ", "✉ 2 ", "↑ v0.3.0 "]);
        let buttons: Vec<_> = spans.iter().map(|(_, b)| *b).collect();
        assert_eq!(
            buttons,
            [
                HeaderButton::Versions,
                HeaderButton::Invitations,
                HeaderButton::Versions
            ]
        );
        let mut icons = News::new(None, 1, None, true, Theme::default());
        let spans = icons.take_fitting(0, 200);
        assert!(spans[0].0.content.starts_with(icons::INVITATION));
        let mut narrow = News::new(None, 2, None, false, Theme::default());
        assert_eq!(texts(&narrow.take_fitting(10, 12)), no_text());
    }
}

//! The label filter's part of the header: the button that opens it, the labels it holds as
//! pills (or how many they are, when the pills do not fit), and the button that clears it,
//! in each of the ways it can be cut down to fit.

use nudo_core::model::Rgb;
use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::pill;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// What the header shows of the label filter.
#[derive(Debug, Clone, Copy)]
pub(in crate::tui) struct FilterProps<'a> {
    /// The labels the list is filtered by, with their colors.
    pub labels: &'a [(String, Rgb)],
    /// The list is on screen: the buttons that filter it by labels and clear the filter
    /// show.
    pub buttons: bool,
    pub theme: Theme,
}

/// What clears the filter.
const CLEAR: &str = "✕";

/// Spans of the label filter's part, each with the button it is, if it is one.
pub(super) type Segment = Vec<(Span<'static>, Option<HeaderButton>)>;

/// Columns a segment takes.
pub(super) fn width(segment: &Segment) -> usize {
    segment.iter().map(|(span, _)| span.width()).sum()
}

/// The ways to show the label filter's part, the richest first, for the header to take the
/// first that fits. The buttons only show while the list is on screen (`buttons`); the
/// labels whenever the list is filtered, so that the filter shows whatever panel is up.
/// With a filter, the `✕` that clears it goes last: the button that opens the filter goes
/// first, then the labels' pills give way to how many they are (when that is narrower),
/// then to nothing.
pub(super) fn variants(filter: &FilterProps, icons: bool) -> Vec<Segment> {
    let open = filter.buttons.then(|| {
        let text = if icons {
            format!("{} ", icons::TAG)
        } else {
            fl!("tui-header-labels-button")
        };
        button(text, HeaderButton::FilterLabels, filter.theme)
    });
    if filter.labels.is_empty() {
        return open.into_iter().collect();
    }
    let clear = filter
        .buttons
        .then(|| button(CLEAR.to_string(), HeaderButton::ClearLabels, filter.theme));
    let pills = pills(filter, icons);
    let text = fl!("tui-header-labels-count", count = filter.labels.len());
    let count: Segment = vec![(Span::styled(format!("  {text}"), filter.theme.dim()), None)];
    let mut labels = vec![pills];
    if width(&count) < width(&labels[0]) {
        labels.push(count);
    }
    let with = |parts: &[Option<&Segment>]| -> Segment {
        parts
            .iter()
            .flatten()
            .flat_map(|p| p.iter().cloned())
            .collect()
    };
    let mut variants: Vec<Segment> = Vec::new();
    if open.is_some() {
        variants.extend(
            labels
                .iter()
                .map(|l| with(&[open.as_ref(), Some(l), clear.as_ref()])),
        );
    }
    variants.extend(labels.iter().map(|l| with(&[Some(l), clear.as_ref()])));
    variants.extend(clear);
    variants
}

/// A button, after a gap.
fn button(text: String, which: HeaderButton, theme: Theme) -> Segment {
    vec![
        (Span::raw("  "), None),
        (
            Span::styled(text, Style::new().fg(theme.accent())),
            Some(which),
        ),
    ]
}

/// The labels of the filter as pills, each after a gap.
fn pills(filter: &FilterProps, rounded: bool) -> Segment {
    let mut spans = Vec::new();
    for (name, color) in filter.labels {
        let (bg, fg) = filter.theme.label_pill(*color);
        spans.push((Span::raw(" "), None));
        let pill = pill::pill(name, bg, fg, rounded);
        spans.extend(pill.into_iter().map(|span| (span, None)));
    }
    spans
}

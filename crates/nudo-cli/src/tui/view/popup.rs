//! The popup open over the panels: the help, the news, the versions, the invitations or a
//! picker, drawn after the panels are dimmed.

use ratatui::Frame;
use ratatui::layout::Rect;

use super::panel::PanelScrollbar;
use crate::tui::app::frame_map::{FrameMap, PopupDrawn, PopupScroll, ScrollPanel};
use crate::tui::app::{App, Modal};
use crate::tui::shared::theme::Theme;

/// Draws the popup `app` has open over `screen`, if any, and returns where it drew it and
/// how far it scrolled, into `map`. `preview` is the room a picker that previews its choice
/// leaves.
pub(super) fn draw_popup(
    frame: &mut Frame,
    app: &App,
    screen: Rect,
    preview: Option<Rect>,
    map: &mut FrameMap,
) {
    let theme = app.chrome().theme();
    let base = |area, first| PopupDrawn {
        area,
        rows: None,
        cells: Vec::new(),
        scroll: Some(PopupScroll::Picker(first)),
        invitation: None,
    };
    map.popup = match app.modal() {
        Modal::Help(help) => {
            let drawn = help.render(screen, frame.buffer_mut(), theme);
            popup_scrollbar(
                map,
                frame,
                theme,
                (drawn.popup, drawn.text),
                drawn.total,
                drawn.scroll.offset,
            );
            Some(PopupDrawn {
                scroll: Some(PopupScroll::Help(drawn.scroll)),
                ..base(drawn.popup, 0)
            })
        }
        Modal::News(news) => {
            let drawn = news.render(screen, frame.buffer_mut(), theme);
            popup_scrollbar(
                map,
                frame,
                theme,
                (drawn.popup, drawn.text),
                drawn.total,
                drawn.scroll.offset,
            );
            Some(PopupDrawn {
                scroll: Some(PopupScroll::News(drawn.scroll)),
                ..base(drawn.popup, 0)
            })
        }
        Modal::Versions(versions) => {
            let drawn = versions.render(screen, frame.buffer_mut(), theme);
            popup_scrollbar(
                map,
                frame,
                theme,
                (drawn.popup, drawn.text),
                drawn.total,
                drawn.scroll.offset,
            );
            Some(PopupDrawn {
                rows: drawn.command,
                scroll: Some(PopupScroll::Versions(drawn.scroll, drawn.hidden)),
                ..base(drawn.popup, 0)
            })
        }
        Modal::Invitations(invitations) => {
            let drawn = invitations.render(screen, frame.buffer_mut(), theme);
            popup_scrollbar(
                map,
                frame,
                theme,
                (drawn.popup, drawn.text),
                drawn.total,
                drawn.scroll.offset,
            );
            Some(PopupDrawn {
                rows: Some(drawn.text),
                cells: drawn.buttons.to_vec(),
                invitation: invitations.selected().cloned().map(Box::new),
                scroll: Some(PopupScroll::Invitations(
                    drawn.scroll,
                    usize::from(drawn.text.height),
                )),
                ..base(drawn.popup, 0)
            })
        }
        Modal::Pick(pick) => {
            let room = pick.room(screen, preview);
            let (first, area) = pick.render(frame, room, theme);
            Some(base(area, first))
        }
        Modal::Labels(labels) | Modal::AddLabels { picker: labels, .. } => {
            let (first, area, rows) = labels.render(frame, screen, theme, app.chrome().icons());
            Some(PopupDrawn {
                rows: Some(rows),
                ..base(area, first)
            })
        }
        Modal::Color { picker: colors, .. } => {
            let (area, cells) = colors.render(frame, screen, theme);
            Some(PopupDrawn {
                cells,
                scroll: None,
                ..base(area, 0)
            })
        }
        _ => None,
    };
}

/// Draws the thick scrollbar of a popup whose `total` rows scroll from row `top`, in its last
/// column, and records its track in `map`. `(popup, text)` are the popup and the rows of its
/// text. It shows only when the rows overflow.
fn popup_scrollbar(
    map: &mut FrameMap,
    frame: &mut Frame,
    theme: Theme,
    (popup, text): (Rect, Rect),
    total: usize,
    top: usize,
) {
    let bar = PanelScrollbar {
        panel: ScrollPanel::Popup,
        total,
        top,
        thick: true,
    };
    map.scrollbars
        .extend(bar.render(popup, text, frame.buffer_mut(), theme));
}

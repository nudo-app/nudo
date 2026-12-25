//! Layout thresholds that both the state and the view read. Panels share the width only
//! when each one gets at least its minimum; otherwise the focused one takes it all.

/// The sidebar's column.
pub const SIDEBAR_WIDTH: u16 = 32;
/// The fewest columns the list gets beside another panel.
pub(in crate::tui) const LIST_MIN_WIDTH: u16 = 50;
/// The fewest columns the detail gets beside the list.
pub(in crate::tui) const DETAIL_MIN_WIDTH: u16 = 45;

/// Below this width the sidebar is hidden.
pub(in crate::tui) const SIDEBAR_MIN_WIDTH: u16 = SIDEBAR_WIDTH + LIST_MIN_WIDTH;
/// Below this width, besides the sidebar, the detail does not fit beside the list.
pub(in crate::tui) const DETAIL_SIDE_MIN_WIDTH: u16 = LIST_MIN_WIDTH + DETAIL_MIN_WIDTH;

/// How many details fit beside the list in `main` columns, the sidebar's apart.
pub(in crate::tui) const fn detail_fit(main: u16) -> usize {
    (main.saturating_sub(LIST_MIN_WIDTH) / DETAIL_MIN_WIDTH) as usize
}

/// How many of the `open` details go beside the list in `main` columns, and how wide each
/// one is: none, one with 45 per cent of them, or several sharing with the list, which
/// keeps the rest. No panel goes under its least width.
pub(in crate::tui) fn detail_widths(main: u16, open: usize) -> (usize, u16) {
    let shown = detail_fit(main).min(open);
    let Ok(count) = u16::try_from(shown) else {
        return (0, 0);
    };
    let width = match count {
        0 => 0,
        1 => u16::try_from(u32::from(main) * 45 / 100)
            .unwrap_or(main)
            .max(DETAIL_MIN_WIDTH),
        _ => (main / (count + 1)).min((main - LIST_MIN_WIDTH) / count),
    };
    (shown, width)
}

/// The first column on screen of a row of `total` columns with room for `fit`, the keys on
/// column `focused`: the last ones, unless the one with the keys would be left out. Column
/// 0 is the list, the rest the open tasks.
pub(in crate::tui) fn first_column(focused: usize, total: usize, fit: usize) -> usize {
    focused.min(total.saturating_sub(fit))
}

/// The widths of `count` columns that share all of `main`, the first ones taking what does
/// not divide.
pub(in crate::tui) fn even_widths(main: u16, count: u16) -> impl Iterator<Item = u16> {
    let count = count.max(1);
    (0..count).map(move |i| main / count + u16::from(i < main % count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_detail_fits_every_time_there_is_room_for_its_least_width() {
        for (main, shown) in [(94, 0), (95, 1), (139, 1), (140, 2), (184, 2), (185, 3)] {
            assert_eq!(detail_widths(main, 3).0, shown, "{main}");
        }
        // Beside the sidebar's column.
        for (width, shown) in [(171, 1), (172, 2), (216, 2), (217, 3)] {
            assert_eq!(detail_widths(width - SIDEBAR_WIDTH, 3).0, shown, "{width}");
        }
        assert_eq!(detail_widths(217, 1).0, 1, "no more than are open");
    }

    #[test]
    fn no_panel_goes_under_its_least_width() {
        for main in DETAIL_SIDE_MIN_WIDTH..600 {
            for open in 1..15 {
                let (shown, width) = detail_widths(main, open);
                let details = width * u16::try_from(shown).unwrap();
                assert!(width >= DETAIL_MIN_WIDTH, "{main} {open}");
                assert!(main - details >= LIST_MIN_WIDTH, "{main} {open}");
            }
        }
    }

    #[test]
    fn without_the_list_the_details_share_all_the_width() {
        for main in DETAIL_SIDE_MIN_WIDTH..=600 {
            let count = u16::try_from(detail_fit(main) + 1).unwrap();
            let widths: Vec<u16> = even_widths(main, count).collect();
            assert_eq!(widths.len(), usize::from(count), "{main}");
            assert_eq!(widths.iter().sum::<u16>(), main, "{main}");
            assert!(widths.iter().all(|w| *w >= DETAIL_MIN_WIDTH), "{main}");
            assert!(widths.iter().max().unwrap() - widths.iter().min().unwrap() <= 1);
        }
    }

    #[test]
    fn the_list_leaves_first_and_comes_back_last() {
        // Room for four columns: the list and three tasks.
        assert_eq!(first_column(3, 4, 4), 0);
        assert_eq!(first_column(4, 5, 4), 1);
        assert_eq!(first_column(5, 6, 4), 2);
        assert_eq!(first_column(1, 6, 4), 1, "the focused one stays in sight");
        assert_eq!(first_column(0, 6, 4), 0);
    }
}

//! Links in notes and comments that the terminal opens itself: each cell of a link's text
//! carries an OSC 8 sequence to its address, as drawn on the screen's buffer.

use ratatui::buffer::{Cell, CellDiffOption};
use ratatui::style::Modifier;

use super::*;
use crate::tui::view::hyperlink::visible;

const W: u16 = 120;
const H: u16 = 30;

/// Opens `due today` beside the list with these notes and one comment.
fn opened(notes: &str, comment_body: &str) -> Fixture {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = notes.into();
    task.comments = vec![comment(f.today, comment_body, local_noon(TODAY))];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    f
}

fn drawn(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer().clone()
}

/// The address the cell links to, if it is a hyperlink.
fn address(cell: &Cell) -> Option<&str> {
    let rest = cell.symbol().strip_prefix("\x1b]8;id=nudo-")?;
    let (_, rest) = rest.split_once(';')?;
    Some(rest.split_once('\x1b')?.0)
}

/// The cells of row `y` that link to `url`, by column.
fn linked(buffer: &Buffer, y: u16, url: &str) -> Vec<u16> {
    (0..W)
        .filter(|&x| address(&buffer[(x, y)]) == Some(url))
        .collect()
}

#[test]
fn links_in_notes_and_comments_carry_their_address_cell_by_cell() {
    let mut f = opened(
        "Read [the docs](https://example.com/docs) or [here](./rel.md).",
        "See https://example.com/c too.",
    );
    let buffer = drawn(&mut f.app);
    let screen = buffer_text(&buffer);
    assert!(
        screen.contains("Read the docs or here ./rel.md."),
        "{screen}"
    );
    assert!(!screen.contains("https://example.com/docs"), "{screen}");

    let (x, y) = spot(&screen, "the docs");
    let cells = linked(&buffer, y, "https://example.com/docs");
    assert_eq!(cells, (x..x + 8).collect::<Vec<_>>());
    for x in cells {
        let cell = &buffer[(x, y)];
        assert_eq!(
            cell.diff_option,
            CellDiffOption::ForcedWidth(std::num::NonZeroU16::MIN)
        );
        assert!(cell.modifier.contains(Modifier::UNDERLINED));
    }
    assert_eq!(visible(buffer[(x, y)].symbol()), "t");
    // The cells around it, and a relative link, are not hyperlinks.
    assert_eq!(address(&buffer[(x - 1, y)]), None);
    assert_eq!(address(&buffer[(x + 8, y)]), None);
    let (x, y) = spot(&screen, "here");
    assert_eq!(address(&buffer[(x, y)]), None);

    let (x, y) = spot(&screen, "https://example.com/c");
    let cells = linked(&buffer, y, "https://example.com/c");
    assert_eq!(cells, (x..x + 21).collect::<Vec<_>>());
}

#[test]
fn an_unchanged_frame_sends_no_link_again() {
    let mut f = opened("[the docs](https://example.com/docs)", "");
    let first = drawn(&mut f.app);
    let second = drawn(&mut f.app);
    assert!(
        (0..H).any(|y| !linked(&first, y, "https://example.com/docs").is_empty()),
        "{}",
        buffer_text(&first)
    );
    assert_eq!(first.diff(&second), []);
}

#[test]
fn a_popup_over_the_detail_leaves_no_link_under_it() {
    let notes: Vec<String> = (0..12)
        .map(|i| format!("- [link number {i}](https://example.com/{i})"))
        .collect();
    let mut f = opened(&notes.join("\n"), "");
    let plain = drawn(&mut f.app);
    let linked_cells = |buffer: &Buffer| {
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&at| address(&buffer[at]).is_some())
            .collect::<Vec<_>>()
    };
    let before = linked_cells(&plain);
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    let help = drawn(&mut f.app);
    let after = linked_cells(&help);
    assert!(after.len() < before.len(), "{}", buffer_text(&help));
    // What is left of the links shows what it showed, and the popup is plain text.
    for at in after {
        assert_eq!(visible(help[at].symbol()), visible(plain[at].symbol()));
    }
    for (x, y) in before {
        let cell = &help[(x, y)];
        if address(cell).is_none() {
            assert_eq!(cell.diff_option, CellDiffOption::None);
        }
    }
}

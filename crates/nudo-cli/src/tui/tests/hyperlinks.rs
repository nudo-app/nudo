//! Web, mail and file links in notes and comments: each cell of a link's text carries an
//! OSC 8 sequence to its address, as drawn on the screen's buffer, for the terminal's
//! modifier-click; a plain click, or `enter` on the one `f`/`F` chose, leaves it for the
//! system's opener, or copies it over SSH.

use ratatui::buffer::{Cell, CellDiffOption};
use ratatui::style::Modifier;

use super::links::link_cell_to;
use super::*;
use crate::tui::app::select::LinkTo;
use crate::tui::tests::fixture::remote_link;
use crate::tui::view::hyperlink::visible;
use nudo_core::model::LinkState;

const W: u16 = 127;
const H: u16 = 40;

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
    // Over the whole screen of a narrow terminal, so that the popup, in the middle, lands
    // on the links.
    f.press(KeyCode::Char('z'));
    let width = 60;
    let drawn = |app: &mut App| {
        let mut terminal = Terminal::new(TestBackend::new(width, H)).unwrap();
        draw(&mut terminal, app);
        terminal.backend().buffer().clone()
    };
    let plain = drawn(&mut f.app);
    let linked_cells = |buffer: &Buffer| {
        (0..H)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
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

/// Opens `due today` beside the list with these notes, at the full size, and draws it.
fn opened_at_size(notes: &str) -> Fixture {
    let mut f = opened(notes, "");
    f.resize(W, H);
    f.screen();
    f
}

/// Lets go of the button where it went down on the start of the link to `url`, with
/// `modifiers` held.
fn click_url(f: &mut Fixture, url: &str, modifiers: KeyModifiers) -> Option<Effect> {
    click_url_at(f, url, modifiers, Instant::now())
}

/// [`click_url`] at the time `now`: clicks on one cell have to be apart, or they are read
/// as a double click, which selects the word.
fn click_url_at(
    f: &mut Fixture,
    url: &str,
    modifiers: KeyModifiers,
    now: Instant,
) -> Option<Effect> {
    let at = link_cell_to(&f.app, &LinkTo::Url(open_url(url)));
    f.app
        .handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now);
    let up = MouseEvent {
        modifiers,
        ..mouse(MouseEventKind::Up(MouseButton::Left), at)
    };
    f.app.handle_mouse(up, now)
}

/// Times for clicks that are each on their own.
#[cfg(unix)]
fn clicks() -> impl Iterator<Item = Instant> {
    let start = Instant::now();
    (0..).map(move |n| start + std::time::Duration::from_secs(10 * n))
}

fn status(app: &App) -> Option<&str> {
    app.chrome().status().map(|s| s.text.as_str())
}

#[test]
fn a_plain_click_on_a_web_link_leaves_it_to_open_as_it_was_encoded() {
    let mut f = opened_at_size("See [the café](https://example.com/café).");
    let url = "https://example.com/caf%C3%A9";
    assert_eq!(click_url(&mut f, url, KeyModifiers::NONE), None);
    assert_eq!(f.app.take_link_to_open(), Some(open_url(url)));
    assert_eq!(f.app.take_link_to_open(), None, "once");
    assert_eq!(f.app.take_clipboard(), None);
    assert_eq!(status(&f.app), None, "the browser coming up says enough");
}

#[test]
fn a_click_with_a_modifier_is_the_terminals_to_open() {
    let mut f = opened_at_size("[the docs](https://example.com/docs)");
    for modifiers in [
        KeyModifiers::CONTROL,
        KeyModifiers::SHIFT,
        KeyModifiers::ALT,
    ] {
        assert_eq!(
            click_url(&mut f, "https://example.com/docs", modifiers),
            None
        );
        assert_eq!(f.app.take_link_to_open(), None, "{modifiers:?}");
    }
}

#[test]
fn mail_links_open_on_a_plain_click_too() {
    let mut f = opened_at_size("Write to <ana@example.com>.");
    click_url(&mut f, "mailto:ana@example.com", KeyModifiers::NONE);
    assert_eq!(
        f.app.take_link_to_open(),
        Some(open_url("mailto:ana@example.com"))
    );
}

/// A file `name` in a new directory, and a task whose notes link it with a `file:` address,
/// which is also given. Nothing is ever opened: the tests read what was left to open.
#[cfg(unix)]
fn with_file_link(name: &str, mode: u32) -> (tempfile::TempDir, String, Fixture) {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join(name);
    std::fs::write(&path, "").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    let url = format!("file://{}", path.display());
    let f = opened_at_size(&format!("[x]({url})"));
    (dir, url, f)
}

#[test]
#[cfg(unix)]
fn a_picture_opens_at_once_even_with_the_execute_permission() {
    let (_dir, url, mut f) = with_file_link("a.png", 0o755);
    click_url(&mut f, &url, KeyModifiers::NONE);
    assert_eq!(f.app.take_link_to_open(), Some(open_url(&url)));
}

#[test]
#[cfg(unix)]
fn a_file_that_can_run_opens_only_after_a_yes() {
    let (_dir, url, mut f) = with_file_link("run", 0o755);
    let answers = [KeyCode::Char('n'), KeyCode::Esc, KeyCode::Char('y')];
    for (answer, now) in answers.into_iter().zip(clicks()) {
        click_url_at(&mut f, &url, KeyModifiers::NONE, now);
        assert_eq!(f.app.take_link_to_open(), None, "asks first");
        let screen = buffer_text(&drawn(&mut f.app));
        assert!(screen.contains("may run something"), "{screen}");
        f.press(answer);
        let opened = (answer == KeyCode::Char('y')).then(|| open_url(&url));
        assert_eq!(f.app.take_link_to_open(), opened, "{answer:?}");
    }
}

#[test]
fn an_address_on_another_machine_asks_first() {
    let url = "file://server/share/a.png";
    let mut f = opened_at_size(&format!("[x]({url})"));
    click_url(&mut f, url, KeyModifiers::NONE);
    assert_eq!(f.app.take_link_to_open(), None);
    let screen = buffer_text(&drawn(&mut f.app));
    assert!(screen.contains("another machine"), "{screen}");
    f.press(KeyCode::Char('y'));
    assert_eq!(f.app.take_link_to_open(), Some(open_url(url)));
}

#[test]
#[cfg(unix)]
fn a_file_that_is_gone_is_not_opened_and_the_footer_says_so() {
    let (dir, url, mut f) = with_file_link("a.txt", 0o644);
    drop(dir);
    click_url(&mut f, &url, KeyModifiers::NONE);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(status(&f.app), Some("That file is not there any more"));
}

#[test]
#[cfg(unix)]
fn a_file_link_is_opened_by_nudo_also_with_a_modifier_and_is_no_hyperlink() {
    let (_dir, url, mut f) = with_file_link("a.txt", 0o644);
    let buffer = drawn(&mut f.app);
    assert!((0..H).all(|y| linked(&buffer, y, &url).is_empty()));
    let held = [
        KeyModifiers::CONTROL,
        KeyModifiers::SHIFT,
        KeyModifiers::ALT,
    ];
    for (modifiers, now) in held.into_iter().zip(clicks()) {
        click_url_at(&mut f, &url, modifiers, now);
        assert_eq!(f.app.take_link_to_open(), Some(open_url(&url)));
    }
}

#[test]
fn dragging_over_a_web_link_only_copies_its_text() {
    let mut f = opened_at_size("[the docs](https://example.com/docs)");
    let (x, y) = link_cell_to(&f.app, &LinkTo::Url(open_url("https://example.com/docs")));
    let now = Instant::now();
    f.app
        .handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), (x, y)), now);
    let to = (x + 7, y);
    f.app
        .handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), to), now);
    f.app
        .handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), to), now);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("the docs"));
}

#[test]
fn over_ssh_a_click_copies_the_address_and_says_why() {
    let mut f = opened_at_size("[the docs](https://example.com/docs)");
    f.app.set_over_ssh(true);
    click_url(&mut f, "https://example.com/docs", KeyModifiers::NONE);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some("https://example.com/docs")
    );
    assert_eq!(
        status(&f.app),
        Some("Link copied: over SSH, nudo cannot open it on your machine")
    );
}

#[test]
fn f_goes_through_task_and_web_links_in_reading_order() {
    let mut f = fixture();
    let late = nudo_core::model::short_id(&f.late);
    let notes = format!("[docs](https://example.com/d) then {late} then <ana@example.com>");
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = notes;
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.resize(W, H);
    f.screen();
    let text = f.app.frame_map().detail_text().unwrap();
    let to: Vec<&LinkTo> = text.links.iter().map(|l| &l.to).collect();
    assert_eq!(
        to,
        [
            &LinkTo::Url(open_url("https://example.com/d")),
            &LinkTo::Task(f.late),
            &LinkTo::Url(open_url("mailto:ana@example.com")),
        ]
    );
    f.press(KeyCode::Char(']'));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(
        f.app.take_link_to_open(),
        Some(open_url("https://example.com/d"))
    );
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today), "it stays");
    f.press(KeyCode::Char('['));
    assert_eq!(f.app.detail().link(), Some(2), "before the first, the last");
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(0), "past the last, the first");
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Enter);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late), "followed");
}

#[test]
fn enter_on_a_chosen_web_link_over_ssh_copies_it() {
    let mut f = opened_at_size("[the docs](https://example.com/docs)");
    f.app.set_over_ssh(true);
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Enter);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some("https://example.com/docs")
    );
}

#[test]
fn a_wrapped_web_link_is_one_stop_reversed_on_every_row() {
    let mut f = opened_at_size(
        "[a link text long enough to wrap onto the next row of the detail panel for \
         sure](https://example.com/long)",
    );
    let text = f.app.frame_map().detail_text().unwrap();
    assert_eq!(text.links.len(), 1);
    let pieces = text.links[0].pieces.clone();
    assert!(pieces.len() > 1, "it wraps: {pieces:?}");
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(0), "one stop");
    let buffer = drawn(&mut f.app);
    let text = f.app.frame_map().detail_text().unwrap();
    let scroll = f.app.detail_scroll().unwrap();
    for piece in pieces {
        let x = text.inner.x + u16::try_from(piece.from).unwrap();
        let y = text.inner.y + u16::try_from(piece.row - scroll).unwrap();
        assert!(
            buffer[(x, y)].modifier.contains(Modifier::REVERSED),
            "{piece:?}"
        );
    }
}

#[test]
fn a_remote_link_a_note_and_a_comment_are_chosen_in_reading_order_and_open_their_own() {
    let remote = "https://github.com/xleon/nudo/issues/552";
    let note = "https://example.com/note";
    let comment_url = "https://example.com/comment";
    let mut f = opened(
        &format!("See [the note]({note})."),
        &format!("And <{comment_url}>."),
    );
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.links = vec![remote_link(remote, "Remote links", LinkState::Open)];
    set_tasks(&mut f.app, tasks);
    f.resize(W, H);
    f.screen();
    let text = f.app.frame_map().detail_text().unwrap();
    let order: Vec<_> = text.links.iter().map(|l| l.to.clone()).collect();
    assert_eq!(
        order,
        [remote, note, comment_url].map(|u| LinkTo::Url(open_url(u)))
    );
    for (n, url) in [remote, note, comment_url].into_iter().enumerate() {
        f.press(KeyCode::Char(']'));
        assert_eq!(f.app.detail().link(), Some(n));
        f.screen();
        assert_eq!(click_url(&mut f, url, KeyModifiers::NONE), None);
        assert_eq!(f.app.take_link_to_open(), Some(open_url(url)));
    }
}

#[test]
fn a_link_in_a_table_cell_carries_its_address_and_opens() {
    let url = "https://example.com/docs";
    let mut f = opened_at_size(&format!("| a | b |\n|---|:-:|\n| x | [docs]({url}) |"));
    let buffer = drawn(&mut f.app);
    let screen = buffer_text(&buffer);
    let (x, y) = spot(&screen, "x │ docs");
    assert_eq!(linked(&buffer, y, url), (x + 4..x + 8).collect::<Vec<_>>());
    assert_eq!(click_url(&mut f, url, KeyModifiers::NONE), None);
    assert_eq!(f.app.take_link_to_open(), Some(open_url(url)));
}

#[test]
fn a_remote_link_in_the_framed_table_carries_its_address_on_its_own_cells() {
    let remote = "https://github.com/xleon/nudo/issues/552";
    let other = "https://github.com/xleon/nudo/issues/553";
    let mut f = opened("", "");
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.links = vec![
        remote_link(remote, "Remote links", LinkState::Open),
        remote_link(other, "Another", LinkState::Unknown),
    ];
    set_tasks(&mut f.app, tasks);
    f.resize(W, H);
    f.screen();
    let buffer = drawn(&mut f.app);
    let screen = buffer_text(&buffer);
    // Past the frame's separator, a column after the bullet; the state is not the link.
    let (x, y) = spot(&screen, "│ • issues/552");
    assert_eq!(
        linked(&buffer, y, remote),
        (x + 4..x + 4 + 10).collect::<Vec<_>>()
    );
    let (x, y) = spot(&screen, "│ • issues/553");
    assert_eq!(linked(&buffer, y, other).first().copied(), Some(x + 4));
    assert_eq!(linked(&buffer, y, remote), Vec::<u16>::new());
}

/// A directory with the file `a.txt`, and notes that name it as a path, inside inline code
/// and outside it, and a file that is not there. The directory is given as the system
/// resolves it.
#[cfg(unix)]
fn with_paths() -> (tempfile::TempDir, String, Fixture) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "").unwrap();
    let root = dir.path().canonicalize().unwrap().display().to_string();
    let notes = format!("Look at `{root}/a.txt` or {root}/gone.txt");
    let f = opened_at_size(&notes);
    (dir, root, f)
}

#[test]
// Unix only: the notes link Unix-style paths (`/x`, `./x`, `~/x`); a Windows drive path is not recognised yet.
#[cfg(unix)]
fn a_path_that_exists_is_a_link_and_one_that_does_not_is_plain_text() {
    let (_dir, root, f) = with_paths();
    let mut f = f;
    let url = open_url(&format!("file://{root}/a.txt"));
    drawn(&mut f.app);
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Enter);
    assert_eq!(f.app.take_link_to_open(), Some(url));
    let buffer = drawn(&mut f.app);
    let all = (0..H).flat_map(|y| (0..W).map(move |x| (x, y)));
    let linked_cells = all.filter(|&at| address(&buffer[at]).is_some()).count();
    assert_eq!(linked_cells, 0, "nudo opens it, not the terminal");
}

#[test]
// Unix only: the notes link Unix-style paths (`/x`, `./x`, `~/x`); a Windows drive path is not recognised yet.
#[cfg(unix)]
fn enter_on_a_path_opens_it_and_over_ssh_copies_its_address() {
    let (_dir, root, mut f) = with_paths();
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Enter);
    assert_eq!(
        f.app.take_link_to_open(),
        Some(open_url(&format!("file://{root}/a.txt")))
    );
    f.app.set_over_ssh(true);
    f.press(KeyCode::Enter);
    assert_eq!(f.app.take_link_to_open(), None);
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some(format!("file://{root}/a.txt").as_str())
    );
}

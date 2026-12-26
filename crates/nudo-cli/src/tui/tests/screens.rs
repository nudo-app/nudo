//! Whole screens pinned as text with insta snapshots, so that a column that moves, a
//! border that breaks or a line that wraps differently fails a test. The `contains`
//! checks of the other modules say what a screen must show; these say where.
//!
//! Each test reaches its screen from the [`Fixture`] with data loads and keys only, checks
//! that it got there, and compares the screen with `snapshots/<name>.snap`. The screen is
//! the text of [`render`] without colour, every row framed in `|` and padded to the
//! terminal's width, so the snapshot pins the width and the height and has no trailing
//! spaces for an editor to strip.
//!
//! The rule: a snapshot says how a screen looks; `assert_eq!` or `contains` says a piece of
//! data or a rule at a boundary (a width where a row changes, a colour, a pure function).
//! Never a `contains` on the whole screen to test the drawing: it passes when the glyph
//! lands in the wrong place. Pin the screen here instead.
//!
//! Nothing on screen may depend on when, where or how often the tests run: [`standard`]
//! gives the tasks fixed ids and creation times (the detail shows both), "today" is the
//! fixture's, and [`assert_screen`] masks our version under the logo, which carries the
//! commit hash.
//!
//! A `.snap` diff is reviewed like code. When a change to the layout is meant:
//!
//! - with `cargo install cargo-insta`: `cargo insta test -p nudo --all-features`, then
//!   `cargo insta review` to accept or reject each change;
//! - without it: `INSTA_UPDATE=always cargo test -p nudo --all-features --
//!   tui::tests::screens`, then `git diff` on the `.snap` files.
//!
//! Check the framed rows and the description of each snapshot (its size and what it
//! shows). With `CI` set, insta fails instead of writing files. The German and Japanese
//! screens run in a child process that speaks the language, as the layout tests of
//! `languages.rs` do; the commands above cover them too.

use std::collections::HashMap;

use nudo_core::model::{Comment, CommentId, LinkState, ProjectPath, StageId};
use unicode_width::UnicodeWidthStr;

use super::nesting::{Spec, edit, with_tree};
use super::*;
use crate::tui::shared::anim;
use crate::tui::shared::factory_layout::FactoryLayout;

/// When every task was created and last changed: a week before [`TODAY`].
const MADE: &str = "2026-10-12";

/// What stands for our version, which changes with every commit.
const VERSION_MASK: &str = "vx.y.z";

/// The standard fixture at `width`×`height`, connected, with `nudo` at a path on this
/// machine, and its tasks pinned (see [`pin_tasks`]).
pub(super) fn standard(width: u16, height: u16) -> Fixture {
    let mut f = Fixture::standard()
        .with_size(width, height)
        .with_live(Live::Connected)
        .build();
    f.app.set_paths(vec![ProjectPath {
        project_id: f.nudo,
        path: "/srv/code/nudo".into(),
    }]);
    pin_tasks(&mut f);
    f
}

/// The first fixed task id; the detail shows its last six digits, `abc100`.
const FIRST_ID: u128 = 0x019a_0000_0000_7000_8000_0000_00ab_c100;

/// Gives every task a fixed id, in the order they load, and fixed times, reloading as
/// the worker does. The ids of `f` follow.
fn pin_tasks(f: &mut Fixture) {
    let selected = selected_title(&f.app);
    let ids: HashMap<TaskId, TaskId> = (f.app.data().tasks().iter().zip(FIRST_ID..))
        .map(|(t, id)| (t.id, TaskId::from_uuid(Uuid::from_u128(id))))
        .collect();
    let tasks = f
        .app
        .data()
        .tasks()
        .iter()
        .cloned()
        .map(|mut t| {
            t.id = ids[&t.id];
            t.parent_id = t.parent_id.map(|id| ids[&id]);
            t.created_at = local_noon(MADE);
            t.updated_at = local_noon(MADE);
            t
        })
        .collect();
    set_tasks(&mut f.app, tasks);
    for id in [&mut f.late, &mut f.today, &mut f.child, &mut f.later] {
        *id = ids[id];
    }
    assert_eq!(
        selected_title(&f.app),
        selected,
        "pinning moved the selection"
    );
}

/// Compares the screen of `f` with the snapshot `name`, described as `what`.
pub(super) fn assert_screen(name: &str, what: &str, f: &mut Fixture) {
    let (width, height) = f.size();
    let text = framed(&mask_version(&f.screen()), width);
    assert_eq!(text.lines().count(), usize::from(height));
    let mut settings = insta::Settings::clone_current();
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.set_description(format!("{width}x{height}: {what}"));
    settings.bind(|| insta::assert_snapshot!(name, text));
}

/// Every row between `|`, padded with spaces to `width` cells.
fn framed(screen: &str, width: u16) -> String {
    // Not `lines()`: the footer band's last row is blank and must stay a row.
    screen
        .split('\n')
        .map(|row| {
            let pad = usize::from(width)
                .checked_sub(row.width())
                .unwrap_or_else(|| panic!("wider than {width}: {row}"));
            format!("|{row}{}|", " ".repeat(pad))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Puts [`VERSION_MASK`] in place of our version label (semver and commit), padded with spaces to the length the
/// version shows: whole, or cut by a popup over the sidebar. Only padding follows the
/// version on its row, so the row comes out the same for any version and commit.
fn mask_version(screen: &str) -> String {
    let version = crate::tui::view::sidebar::version_label(nudo_core::VERSION);
    let mask_row = |row: &str| {
        // A popup can cut the label short, so look for its start, not the whole label.
        let Some(at) = row.find(&format!("v{}", nudo_core::SEMVER)) else {
            return row.to_string();
        };
        // The characters that match are the version's, all ASCII: one byte each.
        let shown = (row[at..].chars().zip(version.chars()))
            .take_while(|(on_screen, ours)| on_screen == ours)
            .count();
        assert!(
            shown >= VERSION_MASK.len(),
            "a version shorter than the mask: {version}"
        );
        let (before, after) = (&row[..at], &row[at + shown..]);
        format!("{before}{VERSION_MASK:<shown$}{after}")
    };
    screen
        .split('\n')
        .map(mask_row)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn list_wide() {
    let mut f = standard(100, 19);
    assert!(f.app.chrome().sidebar_fits() && f.app.chrome().sidebar());
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_screen(
        "list_wide",
        "the home project's list beside the sidebar, with the logo and the version",
        &mut f,
    );
}

#[test]
fn list_wide_sidebar_hidden() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('b'));
    assert!(!f.app.chrome().sidebar());
    assert_screen(
        "list_wide_sidebar_hidden",
        "the list alone after `b`, with the button that shows the sidebar",
        &mut f,
    );
}

#[test]
fn list_with_the_key_hints_off() {
    let mut f = standard(100, 16);
    f.app.set_key_hints(false);
    let screen = f.screen();
    assert!(!screen.contains("? help"), "{screen}");
    assert_screen(
        "list_with_the_key_hints_off",
        "the list with `tui.key_hints` off: no footer, the list reaches the last row",
        &mut f,
    );
}

#[test]
fn list_narrow() {
    let mut f = standard(40, 16);
    assert!(!f.app.chrome().sidebar_fits());
    assert_screen(
        "list_narrow",
        "the list alone, too narrow for the sidebar, and the header on two rows",
        &mut f,
    );
}

#[test]
fn sidebar_narrow() {
    let mut f = standard(40, 10);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert_screen(
        "sidebar_narrow",
        "the sidebar over the whole width, scrolled to the current view",
        &mut f,
    );
}

#[test]
fn detail_beside_list() {
    let mut f = standard(127, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    let notes = [
        "Notes with **bold** and `code` in them.",
        "",
        "- the first point",
        "- the second point",
        "- a third point, long enough to wrap onto the next row of the detail panel",
    ];
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_screen(
        "detail_beside_list",
        "`due today` open beside the list, with its subtask and notes",
        &mut f,
    );
}

#[test]
fn detail_with_dependencies() {
    let mut f = standard(127, 36);
    super::dependencies::open_with_dependencies(&mut f);
    assert_screen(
        "detail_with_dependencies",
        "`due today` open beside the list, depending on two tasks and blocking one, with its pill",
        &mut f,
    );
}

#[test]
fn detail_with_a_stage() {
    let mut f = standard(127, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().stage =
        Some(nudo_core::model::StageId::IN_PROGRESS);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert_screen(
        "detail_with_a_stage",
        "`due today` open beside the list, in the `in-progress` stage, with its row in the header",
        &mut f,
    );
}

#[test]
fn factory_view() {
    use nudo_core::model::StageId;

    let mut f = standard_with_icons(100, 26);
    let mut tasks = f.app.data().tasks().to_vec();
    for (id, stage) in [
        (f.late, StageId::IN_PROGRESS),
        (f.today, StageId::IN_PROGRESS),
        (f.later, StageId::READY),
    ] {
        tasks.iter_mut().find(|t| t.id == id).unwrap().stage = Some(stage);
    }
    set_tasks(&mut f.app, tasks);
    f.press(KeyCode::Char('f'));
    assert!(f.app.list().factory());
    assert_screen(
        "factory_view",
        "the factory view with icons: a section per stage that has tasks, with its count, and the completed filter button",
        &mut f,
    );
}

#[test]
fn factory_layout_picker() {
    let mut f = standard(100, 26);
    f.press(KeyCode::Char('F'));
    assert_screen(
        "factory_layout_picker",
        "the popup of the factory layout, on auto, with what auto does under the list",
        &mut f,
    );
}

#[test]
fn the_stage_row_has_the_bolt_of_the_stage_pill_with_icons() {
    let mut f = standard(127, 34);
    f.app.set_icons(true);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().stage =
        Some(nudo_core::model::StageId::PLANNING);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    let screen = f.screen();
    let row = screen.lines().find(|l| l.contains("stage")).unwrap();
    assert!(
        row.contains(&format!("{} planning", crate::tui::view::icons::AUTO)),
        "{screen}"
    );
}

/// `late one` in `in-progress`, `due today` in `planning` (which does not blink) and `a subtask` in
/// `on-review`, drawn in `phase`.
fn blinking_stages(phase: anim::BlinkPhase) -> Fixture {
    use nudo_core::model::StageId;
    let mut f = standard(100, 22);
    let mut tasks = f.app.data().tasks().to_vec();
    for (id, stage) in [
        (f.late, StageId::IN_PROGRESS),
        (f.today, StageId::PLANNING),
        (f.child, StageId::ON_REVIEW),
        (f.later, StageId::READY),
    ] {
        tasks.iter_mut().find(|t| t.id == id).unwrap().stage = Some(stage);
    }
    set_tasks(&mut f.app, tasks);
    f.app.set_blink_phase(phase);
    f
}

/// The column of `needle` in the first line of `screen` that has it.
fn column_of(screen: &str, needle: &str) -> usize {
    let line = screen.lines().find(|l| l.contains(needle));
    line.and_then(|l| l.find(needle))
        .unwrap_or_else(|| panic!("no `{needle}` in\n{screen}"))
}

#[test]
fn the_stage_pill_goes_before_the_date_and_the_labels() {
    use nudo_core::model::StageId;
    let mut f = blinking_stages(anim::BlinkPhase::On);
    let mut tasks = f.app.data().tasks().to_vec();
    let late = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    late.labels = vec![label("bug", "d93f0b", late.project_id)];
    late.stage = Some(StageId::ON_REVIEW);
    set_tasks(&mut f.app, tasks);
    let screen = f.screen();
    let row = screen.lines().find(|l| l.contains("late one")).unwrap();
    let pills = screen
        .lines()
        .skip_while(|l| !l.contains("late one"))
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let at = |needle: &str| {
        pills
            .find(needle)
            .unwrap_or_else(|| panic!("{needle}: {row}"))
    };
    assert!(at("in review") < at("15 Oct"), "{pills}");
    assert!(at("15 Oct") < at("bug"), "{pills}");
}

#[test]
fn a_task_in_an_unknown_stage_or_completed_has_no_stage_pill() {
    use nudo_core::model::StageId;
    let mut f = blinking_stages(anim::BlinkPhase::On);
    let mut tasks = f.app.data().tasks().to_vec();
    let late = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    late.stage = Some(StageId::UNKNOWN);
    let later = tasks.iter_mut().find(|t| t.id == f.later).unwrap();
    later.completed_at = Some(local_noon("2026-10-19"));
    set_tasks(&mut f.app, tasks);
    let screen = f.screen();
    assert!(!screen.contains("ϟ unknown"), "{screen}");
    assert!(!screen.contains("ϟ ready"), "{screen}");
    assert!(screen.contains("ϟ planning"), "{screen}");
}

#[test]
fn a_stage_pill_does_not_blink() {
    let mut on = blinking_stages(anim::BlinkPhase::On);
    let mut off = blinking_stages(anim::BlinkPhase::Off);
    assert_eq!(
        column_of(&on.screen(), "ϟ in progress"),
        column_of(&off.screen(), "ϟ in progress")
    );
}

#[test]
fn a_subtask_in_the_detail_has_its_stage_pill_before_its_labels() {
    let mut f = blinking_stages(anim::BlinkPhase::Off);
    f.resize(100, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.labels = vec![label("bug", "d93f0b", child.project_id)];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    let screen = f.screen();
    let detail: String = screen
        .lines()
        .map(|l| l.chars().skip(28).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let (review, bug) = (detail.find("ϟ in review"), detail.find("bug"));
    assert!(review.is_some() && review < bug, "{screen}");
}

#[test]
fn stage_marks_in_the_on_phase_of_the_blink() {
    let mut f = blinking_stages(anim::BlinkPhase::On);
    assert_screen(
        "stage_marks_blink_on",
        "`in-progress`, `planning` and the `on-review` subtask show `●` in their colours, `ready` shows `○`; each stage also has its pill",
        &mut f,
    );
}

#[test]
fn stage_marks_in_the_off_phase_of_the_blink() {
    let mut f = blinking_stages(anim::BlinkPhase::Off);
    assert_screen(
        "stage_marks_blink_off",
        "all four show `○`; `in-progress` and `on-review` in their colours; each stage also has its pill",
        &mut f,
    );
}

#[test]
fn the_mark_of_the_open_task_blinks_like_the_one_in_the_list() {
    let mut f = blinking_stages(anim::BlinkPhase::On);
    select(&mut f.app, f.late);
    f.press(KeyCode::Right);
    assert_screen(
        "detail_title_blink_on",
        "`late one` open in `in-progress`: `●` in the stage colour before its title",
        &mut f,
    );
}

#[test]
fn the_subtasks_of_the_detail_blink_with_the_list() {
    let mut f = blinking_stages(anim::BlinkPhase::Off);
    f.resize(100, 34);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert_screen(
        "detail_subtask_blink_off",
        "`due today` open, its `on-review` subtask with an empty mark in the off phase and its stage pill",
        &mut f,
    );
}

#[test]
fn detail_with_long_dependency_titles() {
    let mut f = standard(127, 36);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title =
        "A dependency whose title is long enough to wrap inside its own cell of the table".into();
    set_tasks(&mut f.app, tasks);
    super::dependencies::open_with_dependencies(&mut f);
    assert_screen(
        "detail_with_long_dependency_titles",
        "`due today` open beside the list, one dependency with a title that wraps under its id",
        &mut f,
    );
}

#[test]
fn detail_narrower_than_a_panel_is_cut() {
    let mut f = standard(28, 34);
    super::dependencies::open_with_dependencies(&mut f);
    assert_screen(
        "detail_narrower_than_a_panel_is_cut",
        "`due today` alone in 28 columns, less than a panel: drawn at 32 and cut at the right edge",
        &mut f,
    );
}

#[test]
fn list_with_a_blocked_task() {
    let mut f = standard(100, 20);
    super::dependencies::open_with_dependencies(&mut f);
    f.press(KeyCode::Left);
    f.press(KeyCode::Char('3'));
    assert_eq!(f.app.list().view(), View::All);
    assert_screen(
        "list_with_a_blocked_task",
        "the All view with the pill of `due today`, which waits for two open tasks",
        &mut f,
    );
}

#[test]
fn detail_with_task_links() {
    let mut f = standard(127, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    let notes = [
        "Depends on abc100 (`late one`) and #abc106, not on decade.",
        "",
        "```",
        "abc100 in a code block",
        "```",
    ];
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    f.screen();
    let links = &f.app.frame_map().detail_text().unwrap().links;
    assert_eq!(links.len(), 2, "{links:?}");
    assert_eq!(links[0].to, crate::tui::app::select::LinkTo::Task(f.late));
    assert_screen(
        "detail_with_task_links",
        "`due today` open beside the list, its notes naming `late one` and `other today` by \
         short id (underlined), a hex word that names no task and an id in a code block",
        &mut f,
    );
}

#[test]
fn detail_with_a_chosen_link() {
    let mut f = standard(127, 30);
    let mut tasks = f.app.data().tasks().to_vec();
    let mut notes: Vec<String> = (1..=8).map(|n| format!("Line {n} of the notes.")).collect();
    notes.push("Blocked by abc100 and #abc106.".into());
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.screen();
    f.press(KeyCode::Char('['));
    assert_eq!(f.app.detail().link(), Some(1));
    f.screen();
    assert!(f.app.detail_scroll().is_some_and(|line| line > 0));
    assert_screen(
        "detail_with_a_chosen_link",
        "`due today` open beside the list, scrolled down to the last link in its notes, \
         chosen with F (shown reversed)",
        &mut f,
    );
}

#[test]
fn detail_with_a_chosen_wrapped_web_link() {
    let mut f = standard(127, 30);
    let mut tasks = f.app.data().tasks().to_vec();
    let notes = "Before abc100, [a web link with text long enough to wrap onto the next row \
                 of the detail](https://example.com/long), then the rest.";
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.screen();
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Char(']'));
    assert_eq!(f.app.detail().link(), Some(1));
    assert_screen(
        "detail_with_a_chosen_wrapped_web_link",
        "`due today` open beside the list, its notes naming a task and then a web link that \
         wraps over three rows, chosen with f twice (shown reversed on every row)",
        &mut f,
    );
}

#[test]
fn detail_with_hyperlinks() {
    let mut f = standard(127, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    let notes = [
        "See [the docs](https://example.com/docs), https://example.com/bare and",
        "[the plan](./plan.md).",
        "",
        "![a picture](file:///tmp/a.png) and [a link text long enough to wrap onto the \
         next row of the detail](https://example.com/long).",
    ];
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    assert_screen(
        "detail_with_hyperlinks",
        "`due today` open beside the list, its notes with links the terminal opens (their \
         text only), a bare URL, a relative link with its address beside it, an image and a \
         link text that wraps",
        &mut f,
    );
}

#[test]
fn detail_with_remote_links() {
    use nudo_core::model::LinkState;

    use crate::tui::tests::fixture::remote_link;

    let mut f = standard(127, 34);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = "Short notes.".into();
    task.links = vec![
        remote_link(
            "https://github.com/xleon/nudo/issues/552",
            "Link tasks to the issues and pull requests they come from, with a title long \
             enough to wrap",
            LinkState::Closed,
        ),
        remote_link(
            "https://github.com/xleon/nudo/pull/560",
            "",
            LinkState::Unknown,
        ),
    ];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert_screen(
        "detail_with_remote_links",
        "`due today` open beside the list, with two remote links after its fields, as a bulleted \
         list of short references: a closed one (its task is open, so its state is in yellow) \
         and one with an unknown state",
        &mut f,
    );
}

#[test]
fn detail_with_comments() {
    let mut f = with_comments();
    assert_screen(
        "detail_with_comments",
        "`due today` open beside the list, with two comments after its notes, one in Markdown",
        &mut f,
    );
}

#[test]
fn detail_with_a_highlighted_comment() {
    let mut f = with_comments();
    // Past the subtask and the add button, to the first comment, as the user sees each step.
    for _ in 0..3 {
        f.screen();
        f.press(KeyCode::Down);
    }
    assert!(f.app.detail_comment().is_some());
    assert_screen(
        "detail_with_a_highlighted_comment",
        "`due today` open beside the list, its first comment highlighted with ↓",
        &mut f,
    );
}

/// `due today` with short notes and two comments, one in Markdown, open beside the list.
fn with_comments() -> Fixture {
    let mut f = standard(127, 52);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = "Short notes.".into();
    let this_morning = day(TODAY)
        .and_hms_opt(9, 5, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .to_utc();
    task.comments = vec![
        comment(
            f.today,
            "Should this wait for the release?",
            local_noon("2026-10-17"),
        ),
        comment(
            f.today,
            "Not really:\n\n- the **fix** is small\n- and `nudo` ships it with a long line that has to wrap \
             under the bullet of its item",
            this_morning,
        ),
    ];
    // Their short ids show in the bylines: fixed, so the snapshots do not move.
    for (n, c) in task.comments.iter_mut().enumerate() {
        c.id = CommentId::from_uuid(uuid::Uuid::from_u128(0x00c0_ffee + n as u128));
    }
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    f
}

/// The standard fixture with labels on `late one`, `due today` and its subtask.
fn with_labels(width: u16, height: u16) -> Fixture {
    let mut f = standard(width, height);
    let mut tasks = f.app.data().tasks().to_vec();
    let labels: [(TaskId, &[(&str, &str)]); 3] = [
        (f.late, &[("bug", "d93f0b"), ("priority: high", "b60205")]),
        (f.today, &[("type/feature", "0e8a16"), ("ui", "c5def5")]),
        (f.child, &[("waiting", "fbca04")]),
    ];
    for (id, names) in labels {
        let task = tasks.iter_mut().find(|t| t.id == id).unwrap();
        task.labels = (names.iter())
            .map(|(name, color)| label(name, color, task.project_id))
            .collect();
    }
    set_tasks(&mut f.app, tasks);
    f
}

#[test]
fn list_with_labels() {
    let mut f = with_labels(100, 20);
    f.press(KeyCode::Char('3'));
    assert_eq!(f.app.list().view(), View::All);
    assert_screen(
        "list_with_labels",
        "the All view with label pills after the due date and the project, a subtask's too",
        &mut f,
    );
}

#[test]
fn detail_with_labels() {
    let mut f = with_labels(127, 34);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    assert_screen(
        "detail_with_labels",
        "`due today` open beside the list, with its labels under the title",
        &mut f,
    );
}

#[test]
fn detail_with_labels_comfortable() {
    use nudo_core::config::Density;

    let mut f = with_labels(127, 34);
    f.app.set_density(Density::Comfortable);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    assert_screen(
        "detail_with_labels_comfortable",
        "`due today` open beside the list in the comfortable density, with its labels after the title",
        &mut f,
    );
}

#[test]
fn list_with_ids() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('i'));
    assert!(f.app.chrome().ids());
    assert_screen(
        "list_with_ids",
        "the list with the short id of every task, before its title",
        &mut f,
    );
}

#[test]
fn list_with_ids_comfortable() {
    use nudo_core::config::Density;

    let mut f = standard(100, 20);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.later).unwrap().title =
        "next week, with a title long enough to wrap onto another line".into();
    set_tasks(&mut f.app, tasks);
    f.app.set_density(Density::Comfortable);
    f.press(KeyCode::Char('i'));
    assert_screen(
        "list_with_ids_comfortable",
        "the list in the comfortable density, with the short id of every task and a title that \
         wraps under it",
        &mut f,
    );
}

#[test]
fn help_popup() {
    let mut f = standard(100, 61);
    f.press(KeyCode::Char('?'));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    assert_screen("help_popup", "the help popup over the list", &mut f);
}

#[test]
fn label_picker() {
    use crate::tui::components::label_picker::LabelPicker;

    let mut f = standard(100, 20);
    let labels = [
        ("bug", "d93f0b"),
        ("priority: high", "b60205"),
        ("type/ui", "fbca04"),
    ];
    let labels = labels
        .iter()
        .map(|(name, color)| ((*name).to_string(), color.parse().unwrap()))
        .collect();
    let picker = LabelPicker::new(f.today, "due today".into(), labels, &["bug".into()]);
    f.app.open(Modal::Labels(picker));
    f.press(KeyCode::Down);
    f.press(KeyCode::Char('x'));
    type_text(&mut f.app, "ty");
    assert_screen(
        "label_picker",
        "the label picker filtered by what is typed, with a label checked",
        &mut f,
    );
}

#[test]
fn sidebar_search() {
    let mut f = standard(100, 20);
    f.press(KeyCode::Left);
    f.press(KeyCode::Char('s'));
    type_text(&mut f.app, "o");
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
    assert_screen(
        "sidebar_search",
        "the search at the top of the sidebar, narrowed by typing `o`, with the first match highlighted",
        &mut f,
    );
}

#[test]
fn sidebar_search_narrow() {
    let mut f = standard(40, 12);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    f.press(KeyCode::Char('/'));
    assert_screen(
        "sidebar_search_narrow",
        "the search over the whole width, empty, with the current view highlighted",
        &mut f,
    );
}

#[test]
fn move_picker_with_subtasks() {
    let mut f = standard(100, 20);
    select(&mut f.app, f.today);
    f.press(KeyCode::Char('m'));
    assert_screen(
        "move_picker_with_subtasks",
        "the move picker of a task with subtasks: every task but its own, then the projects",
        &mut f,
    );
}

#[test]
fn confirm_delete_subtask() {
    let mut f = standard(100, 30);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    // As the server's count would ask it.
    f.app.ask(asking_task(f.child, "a subtask", 0, 0));
    assert_screen(
        "confirm_delete_subtask",
        "the question before deleting the subtask highlighted in the detail",
        &mut f,
    );
}

#[test]
fn new_task_input() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "Call the bank");
    assert!(matches!(f.app.modal(), Modal::Input(input) if input.field.text() == "Call the bank"));
    assert_screen(
        "new_task_input",
        "the input of a new task, with its title typed",
        &mut f,
    );
}

#[test]
fn add_row_with_ids() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('i'));
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "Call the bank");
    assert_screen(
        "add_row_with_ids",
        "the draft of a new task with ids visible: its title starts right after the check",
        &mut f,
    );
}

#[test]
fn sibling_draft_with_ids() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('i'));
    let child = f.child;
    select(&mut f.app, child);
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "Call the bank");
    assert_screen(
        "sibling_draft_with_ids",
        "the draft of a sibling subtask with ids visible: its title starts right after the check",
        &mut f,
    );
}

#[test]
fn detail_subtask_draft_with_ids() {
    let mut f = standard(100, 30);
    f.press(KeyCode::Char('i'));
    let today = f.today;
    select(&mut f.app, today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "Call the bank");
    assert_screen(
        "detail_subtask_draft_with_ids",
        "the draft of a new subtask in the detail with ids visible: its title starts right after the check",
        &mut f,
    );
}

#[test]
fn new_task_input_narrow() {
    let mut f = standard(40, 16);
    let title = "Read https://example.com/releases/2026/notes-for-the-next-one";
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, title);
    assert!(matches!(f.app.modal(), Modal::Input(input) if input.field.text() == title));
    assert_screen(
        "new_task_input_narrow",
        "a new task's title that wraps over the footer, cut inside a long word",
        &mut f,
    );
}

#[test]
fn completed_all() {
    let mut f = with_recent_work(standard(100, 31));
    // The work just added has random ids and times of its own.
    pin_tasks(&mut f);
    f.show_done(CompletedFilter::All);
    let shown: Vec<SectionKey> = sections(&f.app).into_iter().map(|(s, _)| s).collect();
    assert!(
        shown.ends_with(&[SectionKey::Yesterday, SectionKey::Completed]),
        "{shown:?}"
    );
    assert_screen(
        "completed_all",
        "every completed task, done today, yesterday and before",
        &mut f,
    );
}

#[test]
fn search_results() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('3'));
    assert_eq!(f.app.list().view(), View::All);
    search(&mut f, "to");
    found(&mut f.app, &["due today", "other today", "tomorrow thing"]);
    assert!(matches!(f.app.modal(), Modal::Input(input) if input.kind == InputKind::Search));
    assert_eq!(
        titles(&f.app),
        ["due today", "other today", "tomorrow thing"]
    );
    assert_screen(
        "search_results",
        "the results of searching all projects for `to`, with the search open",
        &mut f,
    );
}

/// The standard fixture with the `tui.icons` setting on.
fn standard_with_icons(width: u16, height: u16) -> Fixture {
    let mut f = Fixture::standard()
        .with_size(width, height)
        .with_live(Live::Connected)
        .with_icons()
        .build();
    f.app.set_paths(vec![ProjectPath {
        project_id: f.nudo,
        path: "/srv/code/nudo".into(),
    }]);
    pin_tasks(&mut f);
    f
}

#[test]
fn list_wide_icons() {
    let mut f = standard_with_icons(100, 20);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks[0].notes_md = "some notes".into();
    tasks[1].comments = vec![Comment {
        id: CommentId::from_uuid(Uuid::from_u128(7)),
        task_id: tasks[1].id,
        body_md: "seen".into(),
        author: String::new(),
        created_at: tasks[1].created_at,
        ..Comment::default()
    }];
    tasks[2].links = vec![fixture::remote_link(
        "https://github.com/xleon/nudo/issues/1",
        "Remote",
        LinkState::Open,
    )];
    set_tasks(&mut f.app, tasks);
    assert_screen(
        "list_wide_icons",
        "the list beside the sidebar with icons: the views, the sections, the project, \
         the date pills and the marks of notes, comments and a remote",
        &mut f,
    );
}

#[test]
fn list_narrow_icons() {
    let mut f = standard_with_icons(40, 14);
    assert_screen(
        "list_narrow_icons",
        "the narrow list with icons, the sidebar button as an icon",
        &mut f,
    );
}

#[test]
fn detail_narrow_icons() {
    let mut f = standard_with_icons(40, 30);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    assert_screen(
        "detail_narrow_icons",
        "`due today` alone over the whole width with icons, the list button as an icon",
        &mut f,
    );
}

/// The height at which the sidebar shows the logo, the version, the connection, a separator
/// and every view: the views with their separators and the logo's rows, plus the frame, the
/// header, the blank row below it, the footer's two rows and the row above them.
fn sidebar_logo_height(views: usize) -> u16 {
    u16::try_from(2 + 1 + 1 + 1 + views + 2 + 2 + 1 + 1 + 2 + 1).unwrap()
}

#[test]
fn sidebar_logo_short() {
    let views = standard(100, 16).app.views().len();
    // The views with their separators, plus the frame, the header, the footer's two rows
    // and the row above them.
    let mut f = standard(100, u16::try_from(views + 2 + 2 + 2 + 1).unwrap());
    assert_screen(
        "sidebar_logo_short",
        "too short for every view: the logo block scrolls off to keep the current view in sight",
        &mut f,
    );
}

#[test]
fn sidebar_logo_fits() {
    let views = standard(100, 16).app.views().len();
    // The logo's rows, the version, the connection, one separator and the views, plus the
    // frame, the header, the blank row below it, the footer's two rows and the row above
    // them.
    let mut f = standard(
        100,
        u16::try_from(2 + 1 + 1 + 1 + (views + 2) + 2 + 1 + 1 + 2 + 1).unwrap(),
    );
    assert_screen(
        "sidebar_logo_fits",
        "the least height that shows the logo above the views, with the version and the connection",
        &mut f,
    );
}

#[test]
fn sidebar_logo_tall() {
    let views = standard(100, 16).app.views().len();
    let mut f = standard(100, sidebar_logo_height(views));
    assert_screen(
        "sidebar_logo_tall",
        "room for the logo, the version, the connection, a separator and every view",
        &mut f,
    );
}

#[test]
fn sidebar_logo_narrow() {
    let mut f = standard(40, 30);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert_screen(
        "sidebar_logo_narrow",
        "the sidebar over the whole width, with the logo and the version",
        &mut f,
    );
}

/// Each language runs in a process of its own; see `language.rs`. The child runs the
/// ignored tests that match `screens::de`, `screens::ja` or `screens::zh`, which `screens::detail_…`
/// also does: only these modules may hold ignored tests.
mod de {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "de");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn de_list_wide() {
        speak("de");
        let mut f = standard(100, 16);
        assert_screen(
            "de_list_wide",
            "the list beside the sidebar in German, the longest language",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn de_detail() {
        speak("de");
        let mut f = standard(127, 34);
        let mut tasks = f.app.data().tasks().to_vec();
        tasks.iter_mut().find(|t| t.id == f.today).unwrap().stage =
            Some(nudo_core::model::StageId::IN_PROGRESS);
        set_tasks(&mut f.app, tasks);
        select(&mut f.app, f.today);
        f.press(KeyCode::Right);
        assert_screen(
            "de_detail",
            "`due today` open beside the list in German, with its stage",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn de_footer_narrow() {
        speak("de");
        let mut f = standard(40, 10);
        assert_screen(
            "de_footer_narrow",
            "the list and its footer hints in German at 40 columns",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn de_dashboard_tabs() {
        speak("de");
        let mut f = standard(40, 8);
        f.press(KeyCode::Char('p'));
        f.press(KeyCode::Char('2'));
        assert_screen(
            "de_dashboard_tabs",
            "the dashboard's tab bar in German at 40 columns, where not all tabs fit",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn de_dashboard_settings() {
        speak("de");
        let mut f = standard(80, 30);
        f.press(KeyCode::Char('p'));
        f.app
            .set_settings(super::super::dashboard_settings::snapshot());
        assert_screen(
            "de_dashboard_settings",
            "the Settings tab in German, the longest language",
            &mut f,
        );
    }
}

mod es {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "es");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn es_list_wide() {
        speak("es");
        let mut f = standard(100, 16);
        assert_screen(
            "es_list_wide",
            "the list beside the sidebar in Spanish",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn es_list_narrow() {
        speak("es");
        let mut f = standard(40, 16);
        assert_screen(
            "es_list_narrow",
            "the narrow list in Spanish, with the footer hints that fit",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn es_dashboard_settings() {
        speak("es");
        let mut f = standard(80, 30);
        f.press(KeyCode::Char('p'));
        f.app
            .set_settings(super::super::dashboard_settings::snapshot());
        assert_screen(
            "es_dashboard_settings",
            "the Settings tab in Spanish",
            &mut f,
        );
    }
}

mod ja {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "ja");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn ja_list_narrow() {
        speak("ja");
        let mut f = standard(40, 16);
        assert_screen(
            "ja_list_narrow",
            "the narrow list in Japanese, two cells per character",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn ja_dashboard_tabs() {
        speak("ja");
        let mut f = standard(40, 8);
        f.press(KeyCode::Char('p'));
        f.press(KeyCode::Char('2'));
        assert_screen(
            "ja_dashboard_tabs",
            "the dashboard's tab bar in Japanese at 40 columns, where not all tabs fit",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn ja_dashboard_settings() {
        speak("ja");
        let mut f = standard(80, 30);
        f.press(KeyCode::Char('p'));
        f.app
            .set_settings(super::super::dashboard_settings::snapshot());
        assert_screen(
            "ja_dashboard_settings",
            "the Settings tab in Japanese, two cells per character",
            &mut f,
        );
    }
}

mod zh {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "zh-Hans");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn zh_list_narrow() {
        speak("zh-Hans");
        let mut f = standard(40, 16);
        assert_screen(
            "zh_list_narrow",
            "the narrow list in Simplified Chinese, two cells per character",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn zh_detail() {
        speak("zh-Hans");
        let mut f = standard(70, 24);
        f.press(KeyCode::Right);
        assert_screen(
            "zh_detail",
            "the task detail beside the list in Simplified Chinese",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn zh_footer_narrow() {
        speak("zh-Hans");
        let mut f = standard(30, 10);
        assert_screen(
            "zh_footer_narrow",
            "the list and its footer hints at 30 columns in Simplified Chinese",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn zh_dashboard_tabs() {
        speak("zh-Hans");
        let mut f = standard(40, 8);
        f.press(KeyCode::Char('p'));
        f.press(KeyCode::Char('2'));
        assert_screen(
            "zh_dashboard_tabs",
            "the dashboard's tab bar in Simplified Chinese at 40 columns",
            &mut f,
        );
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn zh_dashboard_settings() {
        speak("zh-Hans");
        let mut f = standard(80, 30);
        f.press(KeyCode::Char('p'));
        f.app
            .set_settings(super::super::dashboard_settings::snapshot());
        assert_screen(
            "zh_dashboard_settings",
            "the Settings tab in Simplified Chinese, two cells per character",
            &mut f,
        );
    }
}

/// `due today` with four subtasks, one with a title that wraps and a due date pill, in the
/// list at the given density.
fn parent_with_subtasks(density: nudo_core::config::Density) -> Fixture {
    let mut f = standard(56, 22);
    let mut tasks = f.app.data().tasks().to_vec();
    let project = tasks.iter().find(|t| t.id == f.today).unwrap().project_id;
    let mut first = task("Bump version", project, None, Some(f.today));
    first.position = 2.0;
    let mut wrapped = task(
        "Test the release on the host and check that the update comes through",
        project,
        Some("2026-10-22"),
        Some(f.today),
    );
    wrapped.position = 3.0;
    let mut last = task("Announce", project, None, Some(f.today));
    last.position = 4.0;
    tasks.extend([first, wrapped, last]);
    set_tasks(&mut f.app, tasks);
    f.app.set_density(density);
    f
}

#[test]
fn subtasks_hang_from_their_parent_in_compact() {
    let mut f = parent_with_subtasks(nudo_core::config::Density::Compact);
    assert_screen(
        "subtask_tree_compact",
        "`due today` with four subtasks joined to it by tree lines, compact",
        &mut f,
    );
}

#[test]
fn the_tree_lines_go_through_the_selected_subtask_in_comfortable() {
    let mut f = parent_with_subtasks(nudo_core::config::Density::Comfortable);
    // Today, its parent, "a subtask" and then "Bump version".
    for _ in 0..4 {
        f.press(KeyCode::Down);
    }
    assert_screen(
        "subtask_tree_comfortable_selected",
        "`due today` with four subtasks, the first one selected, comfortable: the tree line \
         goes through the half lines of the selection",
        &mut f,
    );
}

#[test]
fn subtasks_hang_from_their_parent_in_comfortable() {
    let mut f = parent_with_subtasks(nudo_core::config::Density::Comfortable);
    assert_screen(
        "subtask_tree_comfortable",
        "`due today` with four subtasks joined to it by tree lines, comfortable",
        &mut f,
    );
}

/// The edit of a task in its own row, typed and drawn at `width`×`height`.
fn editing_row(mut f: Fixture, id: impl FnOnce(&Fixture) -> TaskId) -> Fixture {
    let id = id(&f);
    select(&mut f.app, id);
    f.press(KeyCode::Char('e'));
    super::label_toggles::offer(&mut f.app, Some(f.nudo), &[("bug", 3), ("ui", 2)]);
    f
}

#[test]
fn edit_row() {
    let f = with_labels(100, 16);
    let mut f = editing_row(f, |f| f.today);
    assert_screen(
        "edit_row",
        "a task with a date and a label edited in its own row: its text, its check and the date and label buttons",
        &mut f,
    );
}

#[test]
fn edit_row_narrow() {
    let mut f = editing_row(standard(40, 16), |f| f.later);
    f.app
        .handle_paste(" with a long title that wraps over rows");
    assert_screen(
        "edit_row_narrow",
        "a task edited in 40 columns, its text wrapping under its title",
        &mut f,
    );
}

#[test]
fn edit_row_subtask_comfortable() {
    let f = parent_with_subtasks(nudo_core::config::Density::Comfortable);
    let mut f = editing_row(f, |f| f.child);
    assert_screen(
        "edit_row_subtask_comfortable",
        "a subtask edited in its row, with its elbow, in the comfortable density",
        &mut f,
    );
}

#[test]
fn edit_row_all_ids() {
    let mut f = standard(100, 16);
    f.press(KeyCode::Char('3'));
    f.press(KeyCode::Char('i'));
    let mut f = editing_row(f, |f| f.today);
    assert_screen(
        "edit_row_all_ids",
        "the All view with ids: a task edited in its row keeps its project and its id",
        &mut f,
    );
}

/// Tasks in four stages, with subtasks, dates, labels, wide characters and a long column,
/// and one completed today.
const BOARD: &[Spec] = &[
    (
        "Write the migration guide",
        0,
        Some(TODAY),
        Some(StageId::OPEN),
    ),
    ("Ship the new importer", 1, None, Some(StageId::OPEN)),
    (
        "翻訳をレビューする 🚀 and check every wide title wraps",
        0,
        None,
        Some(StageId::OPEN),
    ),
    (
        "Pick a name for the release",
        0,
        None,
        Some(StageId::NEEDS_INPUT),
    ),
    (
        "Cache the rows of the list",
        0,
        Some("2026-10-10"),
        Some(StageId::READY),
    ),
    (
        "Supercalifragilisticexpialidocious-identifier-that-never-breaks",
        0,
        None,
        Some(StageId::READY),
    ),
    ("Draw the board", 0, None, Some(StageId::IN_PROGRESS)),
    (
        "Move through its columns",
        1,
        None,
        Some(StageId::IN_PROGRESS),
    ),
    ("Scroll each column", 1, None, Some(StageId::READY)),
    ("Sync after an outage", 0, None, Some(StageId::ON_REVIEW)),
    ("Publish the notes", 0, None, Some(StageId::ON_REVIEW)),
];

/// The factory view of [`BOARD`] as `layout` draws it.
fn board_screen(width: u16, height: u16, layout: FactoryLayout) -> Fixture {
    let (mut f, ids) = with_tree(standard(width, height), BOARD);
    let nudo = f.nudo;
    edit(&mut f.app, ids["Draw the board"], |t| {
        t.labels = vec![label("tui", "#00ff00", nudo)];
    });
    edit(&mut f.app, ids["Publish the notes"], |t| {
        t.completed_at = Some(local_noon(TODAY));
        t.completed_from = t.stage.take();
    });
    f.app.set_factory_layout(layout);
    f.screen();
    f.press(KeyCode::Char('f'));
    dismiss_status(&mut f.app);
    select(&mut f.app, ids["Write the migration guide"]);
    // The keys move through what is on screen.
    f.screen();
    f
}

#[test]
fn factory_board() {
    let mut f = board_screen(150, 30, FactoryLayout::Auto);
    assert_screen(
        "factory_board",
        "the factory view as a board: a column per stage with tasks, each with its header and count, and a window of them with an arrow to the rest",
        &mut f,
    );
}

#[test]
fn factory_board_more_columns() {
    let mut f = board_screen(80, 26, FactoryLayout::Kanban);
    f.press(KeyCode::Right);
    f.press(KeyCode::Right);
    assert_screen(
        "factory_board_more_columns",
        "a board forced on a narrow terminal, moved two columns to the right: the arrows tell there are more on both sides",
        &mut f,
    );
}

#[test]
fn factory_board_with_detail() {
    let mut f = board_screen(160, 30, FactoryLayout::Auto);
    f.press(KeyCode::Enter);
    assert_screen(
        "factory_board_with_detail",
        "the board beside an open task: it stays a board, with the columns that fit and the selected one in sight",
        &mut f,
    );
}

#[test]
fn factory_board_comfortable() {
    let mut f = board_screen(150, 30, FactoryLayout::Auto);
    f.app.set_density(nudo_core::config::Density::Comfortable);
    assert_screen(
        "factory_board_comfortable",
        "the board in the comfortable density: a line under each header and between cards",
        &mut f,
    );
}

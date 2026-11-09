use std::time::{Duration, Instant};

use ratatui::style::Color;

use super::super::live::{ChangeKind, TaskChange};
use super::super::theme::Theme;
use super::*;

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn change(id: Uuid, project_id: Uuid, kind: ChangeKind) -> TaskChange {
    TaskChange {
        id,
        project_id,
        kind,
    }
}

fn footer(app: &App) -> Option<&str> {
    app.status.as_ref().map(|s| s.text.as_str())
}

#[test]
fn a_task_changed_elsewhere_stands_out_and_then_fades() {
    let mut f = fixture();
    let now = Instant::now();
    f.app
        .queue_change(change(f.later, f.nudo, ChangeKind::Updated));
    assert!(!f.app.is_highlighted(f.later));
    f.app.apply_changes(now);
    assert!(f.app.is_highlighted(f.later));
    assert!(!f.app.is_highlighted(f.late));
    assert_eq!(footer(&f.app), None);
    assert_eq!(f.app.next_expiry(now), Some(secs(5)));

    let today = f.app.today;
    assert!(!f.app.tick(now + secs(4), today, false));
    assert!(f.app.is_highlighted(f.later));
    assert!(f.app.tick(now + secs(5), today, false));
    assert!(!f.app.is_highlighted(f.later));
    assert_eq!(f.app.next_expiry(now + secs(5)), None);
}

#[test]
fn what_this_tui_wrote_is_not_highlighted() {
    let mut f = fixture();
    let now = Instant::now();
    f.app.note_own_write(f.later, now);
    f.app
        .queue_change(change(f.later, f.nudo, ChangeKind::Updated));
    f.app
        .queue_change(change(f.late, f.nudo, ChangeKind::Updated));
    f.app.apply_changes(now);
    assert!(!f.app.is_highlighted(f.later));
    assert!(f.app.is_highlighted(f.late));

    // Not for ever: the write is forgotten after a few seconds.
    let today = f.app.today;
    f.app.tick(now + secs(6), today, false);
    f.app
        .queue_change(change(f.later, f.nudo, ChangeKind::Updated));
    f.app.apply_changes(now + secs(6));
    assert!(f.app.is_highlighted(f.later));
}

#[test]
fn own_writes_outside_the_list_say_nothing_in_the_footer() {
    let mut f = fixture();
    let now = Instant::now();
    let gone = Uuid::now_v7();
    f.app.note_own_write(gone, now);
    f.app
        .queue_change(change(gone, f.other, ChangeKind::Deleted));
    f.app.apply_changes(now);
    assert_eq!(footer(&f.app), None);
}

#[test]
fn changes_outside_the_list_go_to_the_footer_in_one_line() {
    let mut f = fixture();
    let now = Instant::now();
    let inbox = f.app.inbox().unwrap();
    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Created));
    f.app.apply_changes(now);
    assert_eq!(footer(&f.app), Some("+1 task in other"));

    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Created));
    f.app
        .queue_change(change(Uuid::now_v7(), inbox, ChangeKind::Created));
    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Deleted));
    f.app.apply_changes(now);
    assert_eq!(
        footer(&f.app),
        Some("+2 tasks in other, 1 task changed in other, +1 task in Inbox")
    );
}

#[test]
fn the_counts_start_over_once_the_footer_shows_something_else() {
    let mut f = fixture();
    let now = Instant::now();
    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Created));
    f.app.apply_changes(now);
    f.app.set_status("Done: something", false);
    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Created));
    f.app.apply_changes(now);
    assert_eq!(footer(&f.app), Some("+1 task in other"));
}

#[test]
fn an_error_in_the_footer_is_left_alone() {
    let mut f = fixture();
    f.app.set_status("it broke", true);
    f.app
        .queue_change(change(Uuid::now_v7(), f.other, ChangeKind::Created));
    f.app.apply_changes(Instant::now());
    assert_eq!(footer(&f.app), Some("it broke"));
}

#[test]
fn a_change_that_does_not_say_what_changed_highlights_nothing() {
    let mut f = fixture();
    // A resync or a reconnection sends no `TaskChange`: nothing is queued.
    f.app.apply_changes(Instant::now());
    assert!(!f.app.is_highlighted(f.later));
    assert_eq!(footer(&f.app), None);
}

#[test]
fn the_selected_row_keeps_the_selection_background() {
    the_selected_row_keeps_the_selection_background_with(Theme::new(false, false));
}

#[test]
fn the_selected_row_keeps_a_background_derived_from_the_terminal() {
    let theme = Theme::new(false, true).with_background((30, 30, 46));
    assert!(matches!(theme.selection_bg(), Color::Rgb(..)));
    the_selected_row_keeps_the_selection_background_with(theme);
}

fn the_selected_row_keeps_the_selection_background_with(theme: Theme) {
    let mut f = Fixture::standard().with_theme(theme).build();
    f.app
        .queue_change(change(f.late, f.nudo, ChangeKind::Updated));
    f.app
        .queue_change(change(f.later, f.nudo, ChangeKind::Updated));
    f.app.apply_changes(Instant::now());
    select(&mut f.app, f.late);

    let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
    terminal.draw(|frame| ui::draw(frame, &f.app)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    let background = |title: &str| {
        (0..30)
            .find_map(|y| {
                let line: Vec<&str> = (0..80).map(|x| buffer[(x, y)].symbol()).collect();
                let text = line.concat();
                text.find(title).map(|at| {
                    let x = text[..at].chars().count() as u16;
                    buffer[(x, y)].bg
                })
            })
            .unwrap()
    };
    let theme = f.app.theme;
    assert_eq!(background("late one"), theme.selection_bg());
    assert_eq!(background("next week"), theme.highlight().bg.unwrap());
    assert_eq!(background("someday"), Color::Reset);
}

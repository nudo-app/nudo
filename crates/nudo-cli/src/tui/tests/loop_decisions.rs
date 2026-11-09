//! What the event loop decides, without running it: how long it waits, when live events
//! reload, what each live event and terminal event does, mouse capture and the sidebar.

use std::time::{Duration, Instant};

use ratatui::crossterm::event::{Event, KeyEventKind};

use super::super::event_loop::{
    BUSY_POLL, Handling, IDLE_WAIT, LiveAction, RELOAD_DEBOUNCE, Reloads, Timers, handling,
    on_live, sidebar_visible, wants_mouse,
};
use super::super::live::{ChangeKind, LiveEvent, TaskChange};
use super::super::worker::Worker;
use super::*;
use crate::tui::app::LoadState;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn idle() -> Timers {
    Timers {
        animating: false,
        highlight: None,
        busy: false,
        search: None,
        reorder: None,
    }
}

#[test]
fn an_idle_loop_waits_for_the_clock() {
    assert_eq!(idle().wait(), IDLE_WAIT);
    // No timer makes it wait longer.
    let late = Some(IDLE_WAIT + ms(1));
    let all_late = Timers {
        highlight: late,
        search: late,
        reorder: late,
        ..idle()
    };
    assert_eq!(all_late.wait(), IDLE_WAIT);
}

#[test]
fn the_logo_wakes_the_loop_for_each_step() {
    let animating = Timers {
        animating: true,
        ..idle()
    };
    assert_eq!(animating.wait(), ui::LOGO_STEP);
    let sooner = Timers {
        search: Some(ui::LOGO_STEP / 2),
        ..animating
    };
    assert_eq!(sooner.wait(), ui::LOGO_STEP / 2);
}

#[test]
fn the_first_timer_to_be_up_wins() {
    let timers = Timers {
        highlight: Some(ms(120)),
        search: Some(ms(80)),
        reorder: Some(ms(150)),
        ..idle()
    };
    assert_eq!(timers.wait(), ms(80));
    let highlight = Timers {
        highlight: Some(ms(40)),
        ..timers
    };
    assert_eq!(highlight.wait(), ms(40));
    let reorder = Timers {
        reorder: Some(ms(10)),
        ..timers
    };
    assert_eq!(reorder.wait(), ms(10));
    let search_now = Timers {
        search: Some(Duration::ZERO),
        ..timers
    };
    assert_eq!(search_now.wait(), Duration::ZERO);
}

#[test]
fn work_on_its_way_shortens_the_wait() {
    let busy = Timers {
        busy: true,
        ..idle()
    };
    assert_eq!(busy.wait(), BUSY_POLL);
    let sooner = Timers {
        reorder: Some(BUSY_POLL / 3),
        ..busy
    };
    assert_eq!(sooner.wait(), BUSY_POLL / 3);
    let later = Timers {
        highlight: Some(BUSY_POLL * 2),
        ..busy
    };
    assert_eq!(later.wait(), BUSY_POLL);
}

#[test]
fn timers_come_from_the_app_and_the_worker() {
    let f = fixture();
    let (mut worker, _requests, _responses) = Worker::channels();
    assert_eq!(Timers::of(&f.app, &worker, Instant::now()), idle());
    worker.reload();
    assert!(Timers::of(&f.app, &worker, Instant::now()).busy);
}

#[test]
fn a_highlight_wakes_the_loop_when_it_fades() {
    let mut f = fixture();
    let (worker, _requests, _responses) = Worker::channels();
    let now = Instant::now();
    f.app.queue_change(TaskChange {
        id: f.later,
        project_id: f.nudo,
        kind: ChangeKind::Updated,
    });
    f.app.apply_changes_before(1, now);
    let timers = Timers::of(&f.app, &worker, now);
    assert!(timers.highlight.is_some_and(|left| left > Duration::ZERO));
    assert_eq!(timers.wait(), IDLE_WAIT, "it fades in seconds");
}

#[test]
fn typing_a_search_wakes_the_loop_when_it_is_due() {
    let mut f = fixture();
    let (worker, _requests, _responses) = Worker::channels();
    f.app.handle_key(key(KeyCode::Char('/')));
    type_text(&mut f.app, "late");
    let search = Timers::of(&f.app, &worker, Instant::now()).search;
    assert!(search.is_some_and(|left| left <= crate::tui::app::SEARCH_DEBOUNCE));
}

#[test]
fn moving_a_task_wakes_the_loop_when_its_place_is_due() {
    let mut f = fixture();
    let (worker, _requests, _responses) = Worker::channels();
    let mut tasks = f.app.tasks.clone();
    let (one, two) = (
        task("one", f.nudo, None, None),
        task("two", f.nudo, None, None),
    );
    let moved = two.id;
    tasks.extend([one, two]);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, moved);
    f.app.handle_key(key(KeyCode::Char('J')));
    let reorder = Timers::of(&f.app, &worker, Instant::now()).reorder;
    assert!(reorder.is_some_and(|left| left <= crate::tui::app::REORDER_DEBOUNCE));
}

#[test]
fn the_logo_coming_into_view_animates() {
    let mut f = fixture();
    let (worker, _requests, _responses) = Worker::channels();
    let today = f.app.today;
    f.app.tick(Instant::now(), today, true);
    let timers = Timers::of(&f.app, &worker, Instant::now());
    assert!(timers.animating);
    assert_eq!(timers.wait(), ui::LOGO_STEP);
}

#[test]
fn live_changes_reload_once_per_pause() {
    let start = Instant::now();
    let mut reloads = Reloads::new(start);
    assert!(
        !reloads.due(start + RELOAD_DEBOUNCE),
        "nothing was announced"
    );

    reloads.changed();
    reloads.changed();
    assert!(!reloads.due(start + RELOAD_DEBOUNCE - ms(1)));
    assert!(reloads.due(start + RELOAD_DEBOUNCE));
    assert!(!reloads.due(start + RELOAD_DEBOUNCE * 4), "once");

    // The next pause counts from that reload.
    let last = start + RELOAD_DEBOUNCE;
    reloads.changed();
    assert!(!reloads.due(last + RELOAD_DEBOUNCE - ms(1)));
    assert!(reloads.due(last + RELOAD_DEBOUNCE));
}

#[test]
fn a_reload_for_another_reason_pushes_the_next_one_back() {
    let start = Instant::now();
    let mut reloads = Reloads::new(start);
    reloads.changed();
    reloads.reloaded(start + ms(200));
    assert!(!reloads.due(start + RELOAD_DEBOUNCE));
    assert!(reloads.due(start + ms(200) + RELOAD_DEBOUNCE));
}

#[test]
fn a_reload_asked_long_ago_lets_the_first_change_reload_at_once() {
    let start = Instant::now();
    let mut reloads = Reloads::new(start);
    let later = start + RELOAD_DEBOUNCE * 10;
    reloads.changed();
    assert!(reloads.due(later));
}

fn not_a_task(_: &App, _: Uuid) -> bool {
    panic!("only task events ask")
}

#[test]
fn a_connection_asks_for_the_version_of_the_server() {
    let mut f = fixture();
    f.app.set_live(Live::Connecting);
    let action = on_live(&mut f.app, LiveEvent::Connected, not_a_task);
    assert_eq!(action, LiveAction::Health);
    assert_eq!(f.app.live, Live::Connected);
}

#[test]
fn a_disconnection_says_why_and_forgets_the_version() {
    let mut f = fixture();
    f.app.set_live(Live::Connected);
    f.app.set_server_version(Some("1.2.3"));
    let event = LiveEvent::Disconnected(Offline::Unauthorized);
    assert_eq!(on_live(&mut f.app, event, not_a_task), LiveAction::Nothing);
    assert_eq!(f.app.live, Live::Offline(Offline::Unauthorized));
    assert_eq!(f.app.server_version, None);
}

#[test]
fn a_change_reloads() {
    let mut f = fixture();
    let action = on_live(&mut f.app, LiveEvent::Changed, not_a_task);
    assert_eq!(action, LiveAction::Reload);
    assert_eq!(f.app.pending_changes(), 0);
}

#[test]
fn a_task_change_waits_for_a_reload_unless_the_one_on_its_way_shows_it() {
    let mut f = fixture();
    let change = TaskChange {
        id: f.late,
        project_id: f.nudo,
        kind: ChangeKind::Updated,
    };
    let mut asked = None;
    let action = on_live(&mut f.app, LiveEvent::Task(change), |_, id| {
        asked = Some(id);
        true
    });
    assert_eq!(action, LiveAction::Nothing);
    assert_eq!(asked, Some(f.late));
    assert_eq!(f.app.pending_changes(), 0);

    let action = on_live(&mut f.app, LiveEvent::Task(change), |_, _| false);
    assert_eq!(action, LiveAction::Reload);
    assert_eq!(f.app.pending_changes(), 1);
}

#[test]
fn only_left_clicks_drags_and_the_wheel_count() {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::ScrollUp,
        MouseEventKind::ScrollDown,
    ] {
        let event = Event::Mouse(mouse(kind, (3, 4)));
        assert_eq!(handling(&event), Handling::Queue, "{kind:?}");
    }
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Down(MouseButton::Right),
        MouseEventKind::Down(MouseButton::Middle),
        MouseEventKind::Drag(MouseButton::Right),
        MouseEventKind::Up(MouseButton::Middle),
        MouseEventKind::ScrollLeft,
        MouseEventKind::ScrollRight,
    ] {
        let event = Event::Mouse(mouse(kind, (3, 4)));
        assert_eq!(handling(&event), Handling::Ignore, "{kind:?}");
    }
}

#[test]
fn pressed_keys_and_pastes_queue_and_the_rest_redraws() {
    let press = key(KeyCode::Char('a'));
    assert_eq!(handling(&Event::Key(press)), Handling::Queue);
    assert_eq!(handling(&Event::Paste("text".into())), Handling::Queue);
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        let other = KeyEvent { kind, ..press };
        assert_eq!(handling(&Event::Key(other)), Handling::Redraw, "{kind:?}");
    }
    for event in [Event::Resize(80, 24), Event::FocusGained, Event::FocusLost] {
        assert_eq!(handling(&event), Handling::Redraw, "{event:?}");
    }
}

#[test]
fn the_mouse_is_captured_only_on_the_panels_with_data() {
    let mut f = fixture();
    assert!(wants_mouse(&f.app));

    f.app.set_load_state(LoadState::Loading);
    assert!(!wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Failed("down".into()));
    assert!(!wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Ready);

    f.app.handle_key(key(KeyCode::Char('?')));
    assert_eq!(f.app.mode, Mode::Help);
    assert!(!wants_mouse(&f.app));
    f.app.handle_key(key(KeyCode::Esc));

    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(f.app.mode, Mode::Input(_)));
    assert!(!wants_mouse(&f.app));
}

#[test]
fn the_sidebar_shows_in_its_column_or_over_everything_while_focused() {
    let (wide, narrow) = (ui::SIDEBAR_MIN_WIDTH + 40, ui::SIDEBAR_MIN_WIDTH - 1);
    for (width, shown, focus, visible) in [
        (wide, true, Focus::List, true),
        (wide, true, Focus::Sidebar, true),
        (wide, false, Focus::List, false),
        (narrow, true, Focus::List, false),
        (narrow, false, Focus::Sidebar, true),
        (narrow, true, Focus::Sidebar, true),
    ] {
        let f = Fixture::standard()
            .with_size(width, 30)
            .with_sidebar(shown)
            .focused(focus)
            .build();
        assert_eq!(f.app.sidebar_fits, width == wide);
        assert_eq!(
            sidebar_visible(&f.app),
            visible,
            "width {width}, shown {shown}, {focus:?}"
        );
    }
}

//! What the event loop decides, without running it: how long it waits, when live events
//! reload, what each live event and terminal event does, mouse capture and the sidebar.

use std::time::{Duration, Instant};

use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{Event, KeyEventKind};

use super::*;
use crate::tui::app::LoadState;
use crate::tui::runtime::event_loop::{
    BUSY_POLL, COLOUR_CHECK, COLOUR_CHECK_MAX, IDLE_WAIT, LiveAction, RELOAD_CAP, RELOAD_DEBOUNCE,
    Reloads, Timers, colour_check_after, on_live, sidebar_visible, wants_mouse,
};
use crate::tui::runtime::live::LiveEvent;
use crate::tui::runtime::msg::{Background, BgMsg};
use crate::tui::runtime::worker::{Request, Response};
use crate::tui::shared::anim;
use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use crate::tui::shared::live::{ChangeKind, TaskChange};
use crate::tui::shared::msg::{self, Msg, Read};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// A millisecond before `at`.
fn just_before(at: Instant) -> Instant {
    at.checked_sub(ms(1)).unwrap()
}

fn idle() -> Timers {
    Timers {
        animating: false,
        highlight: None,
        busy: false,
        search: None,
        reorder: None,
        reload: None,
        restart: None,
        blink: None,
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
        reload: late,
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
    assert_eq!(animating.wait(), anim::LOGO_STEP);
    let sooner = Timers {
        search: Some(anim::LOGO_STEP / 2),
        ..animating
    };
    assert_eq!(sooner.wait(), anim::LOGO_STEP / 2);
}

#[test]
fn a_blinking_task_wakes_the_loop_when_it_changes_phase() {
    let blinking = Timers {
        blink: Some(anim::BLINK_HALF),
        ..idle()
    };
    assert_eq!(blinking.wait(), IDLE_WAIT.min(anim::BLINK_HALF));
    let sooner = Timers {
        blink: Some(ms(40)),
        ..idle()
    };
    assert_eq!(sooner.wait(), ms(40));
}

#[test]
fn the_blink_timer_needs_an_open_blinking_task() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    let now = Instant::now();
    let blink = |app: &App| Timers::of(app, &worker, &Reloads::default(), now).blink;
    assert_eq!(blink(&f.app), None, "no task is in a stage");
    let mut tasks = f.app.data().tasks().to_vec();
    let open = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    open.stage = Some(nudo_core::model::StageId::READY);
    set_tasks(&mut f.app, tasks.clone());
    assert_eq!(blink(&f.app), None, "`ready` does not blink");
    let open = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    open.stage = Some(nudo_core::model::StageId::IN_PROGRESS);
    set_tasks(&mut f.app, tasks.clone());
    assert!(blink(&f.app).is_some_and(|left| left <= anim::BLINK_HALF));
    // The same stage on a task of another project, outside the view, arms nothing.
    let mut elsewhere = tasks.clone();
    elsewhere.iter_mut().find(|t| t.id == f.late).unwrap().stage = None;
    let other = elsewhere
        .iter_mut()
        .find(|t| t.project_id != f.nudo)
        .unwrap();
    other.stage = Some(nudo_core::model::StageId::IN_PROGRESS);
    set_tasks(&mut f.app, elsewhere);
    assert_eq!(blink(&f.app), None, "a task outside the view");
    let done = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    done.completed_at = Some(done.created_at);
    set_tasks(&mut f.app, tasks);
    assert_eq!(blink(&f.app), None, "a completed task does not blink");
}

#[test]
fn the_open_task_arms_the_blink_even_when_the_list_does_not_show_it() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    let now = Instant::now();
    let blink = |app: &App| Timers::of(app, &worker, &Reloads::default(), now).blink;
    let mut tasks = f.app.data().tasks().to_vec();
    let open = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    open.stage = Some(nudo_core::model::StageId::IN_PROGRESS);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.late);
    f.app.open_detail();
    // The selection goes to the section header, the detail stays on the task, and the
    // folded section takes the task's row out of the list.
    f.press(KeyCode::Up);
    let Some(Row::Section { key, .. }) = f.app.rows().first().cloned() else {
        panic!("the list starts with a section");
    };
    f.app.toggle_section(key);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
    let listed = f
        .app
        .rows()
        .iter()
        .any(|row| matches!(row, Row::Task { id, .. } if *id == f.late));
    assert!(!listed, "the row of the open task is folded away");
    assert!(blink(&f.app).is_some(), "the open task is in `in-progress`");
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
    let reload = Timers {
        reload: Some(ms(25)),
        ..timers
    };
    assert_eq!(reload.wait(), ms(25));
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
fn timers_come_from_the_app_the_worker_and_the_notices() {
    let f = fixture();
    let (mut worker, _requests, _responses) = fake_channels();
    let now = Instant::now();
    let mut reloads = Reloads::default();
    assert_eq!(Timers::of(&f.app, &worker, &reloads, now), idle());
    reloads.changed(now);
    let timers = Timers::of(&f.app, &worker, &reloads, now);
    assert_eq!(timers.reload, Some(RELOAD_DEBOUNCE));
    assert_eq!(timers.wait(), IDLE_WAIT.min(RELOAD_DEBOUNCE));
    worker.reload();
    assert!(Timers::of(&f.app, &worker, &reloads, now).busy);
}

#[test]
fn a_highlight_wakes_the_loop_when_it_fades() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    let now = Instant::now();
    let change = TaskChange {
        id: f.later,
        project_id: f.nudo,
        kind: ChangeKind::Updated,
    };
    f.app.queue_change(change, 1);
    f.app.apply_changes(1, now);
    let timers = Timers::of(&f.app, &worker, &Reloads::default(), now);
    assert!(timers.highlight.is_some_and(|left| left > Duration::ZERO));
    assert_eq!(timers.wait(), IDLE_WAIT, "it fades in seconds");
}

#[test]
fn typing_a_search_wakes_the_loop_when_it_is_due() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    f.app.handle_key(key(KeyCode::Char('/')));
    type_text(&mut f.app, "late");
    let search = Timers::of(&f.app, &worker, &Reloads::default(), Instant::now()).search;
    assert!(search.is_some_and(|left| left <= crate::tui::app::SEARCH_DEBOUNCE));
}

#[test]
fn moving_a_task_wakes_the_loop_when_its_place_is_due() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    let mut tasks = f.app.data().tasks().to_vec();
    let (one, two) = (
        task("one", f.nudo, None, None),
        task("two", f.nudo, None, None),
    );
    let moved = two.id;
    tasks.extend([one, two]);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, moved);
    f.app.handle_key(key(KeyCode::Char('j')));
    let reorder = Timers::of(&f.app, &worker, &Reloads::default(), Instant::now()).reorder;
    assert!(reorder.is_some_and(|left| left <= crate::tui::app::REORDER_DEBOUNCE));
}

#[test]
fn the_logo_coming_into_view_animates() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    let today = f.app.today();
    f.app.tick(Instant::now(), today, true);
    let timers = Timers::of(&f.app, &worker, &Reloads::default(), Instant::now());
    assert!(timers.animating);
    assert_eq!(timers.wait(), anim::LOGO_STEP);
}

#[test]
fn notices_reload_once_they_stop() {
    let start = Instant::now();
    let mut reloads = Reloads::default();
    assert!(!reloads.due(start + RELOAD_CAP), "nothing was announced");

    // Ten notices 10 ms apart: one reload, 300 ms after the last.
    let last = start + ms(90);
    for n in 0..10 {
        let now = start + ms(10 * n);
        reloads.changed(now);
        assert!(!reloads.due(now));
    }
    assert!(!reloads.due(just_before(last + RELOAD_DEBOUNCE)));
    assert!(reloads.due(last + RELOAD_DEBOUNCE));
    assert!(!reloads.due(last + RELOAD_DEBOUNCE * 4), "once");

    // The next ones wait for a quiet time of their own.
    let next = last + RELOAD_DEBOUNCE * 5;
    reloads.changed(next);
    assert!(!reloads.due(just_before(next + RELOAD_DEBOUNCE)));
    assert!(reloads.due(next + RELOAD_DEBOUNCE));
}

#[test]
fn notices_that_never_stop_reload_within_the_cap() {
    let start = Instant::now();
    let mut reloads = Reloads::default();
    let mut now = start;
    while now < start + RELOAD_CAP {
        reloads.changed(now);
        assert!(!reloads.due(now));
        now += ms(200);
    }
    assert!(!reloads.due(just_before(start + RELOAD_CAP)));
    assert!(reloads.due(start + RELOAD_CAP));

    // The cap counts again from the first notice after that reload.
    reloads.changed(start + RELOAD_CAP + ms(100));
    assert!(!reloads.due(just_before(start + RELOAD_CAP + ms(100) + RELOAD_DEBOUNCE)));
}

#[test]
fn the_wait_for_a_reload_is_the_time_left() {
    let start = Instant::now();
    let mut reloads = Reloads::default();
    assert_eq!(reloads.wait(start), None);
    reloads.changed(start);
    assert_eq!(reloads.wait(start), Some(RELOAD_DEBOUNCE));
    assert_eq!(
        reloads.wait(start + ms(100)),
        Some(RELOAD_DEBOUNCE.checked_sub(ms(100)).unwrap())
    );
    // A later notice pushes it back, but never past the cap.
    reloads.changed(start + ms(800));
    assert_eq!(
        reloads.wait(start + ms(800)),
        Some(RELOAD_CAP.checked_sub(ms(800)).unwrap())
    );
    assert_eq!(reloads.wait(start + RELOAD_CAP * 2), Some(Duration::ZERO));
    assert!(reloads.due(start + RELOAD_CAP));
    assert_eq!(reloads.wait(start + RELOAD_CAP), None);
}

#[test]
fn a_burst_of_ten_task_events_sends_one_reload() {
    let mut f = fixture();
    let (mut worker, requests, _responses) = fake_channels();
    let mut reloads = Reloads::default();
    let start = Instant::now();
    let mut now = start;
    for _ in 0..10 {
        let change = TaskChange {
            id: f.late,
            project_id: f.nudo,
            kind: ChangeKind::Updated,
        };
        let shown_by = worker.next_generation();
        if on_live(&mut f.app, LiveEvent::Task(change), shown_by) == LiveAction::Reload {
            reloads.changed(now);
        }
        // What the loop does after each turn.
        if reloads.due(now) {
            worker.reload();
        }
        worker.poll(&mut f.app);
        now += ms(10);
    }
    let last = now.checked_sub(ms(10)).unwrap();
    for at in [last + RELOAD_DEBOUNCE, last + RELOAD_DEBOUNCE * 2] {
        if reloads.due(at) {
            worker.reload();
        }
        worker.poll(&mut f.app);
    }
    let loads = requests
        .try_iter()
        .filter(|request| matches!(request, Request::Load { .. }))
        .count();
    assert_eq!(loads, 1);
}

#[test]
fn a_connection_asks_for_the_version_of_the_server() {
    let mut f = fixture();
    f.app.set_live(Live::Connecting);
    let action = on_live(&mut f.app, LiveEvent::Connected, 1);
    assert_eq!(action, LiveAction::Health);
    assert_eq!(f.app.chrome().live().clone(), Live::Connected);
}

#[test]
fn a_disconnection_says_why_and_forgets_the_version() {
    let mut f = fixture();
    f.app.set_live(Live::Connected);
    f.app.set_server_api(Some(1));
    let event = LiveEvent::Disconnected(Offline::Unauthorized);
    assert_eq!(on_live(&mut f.app, event, 1), LiveAction::Nothing);
    assert_eq!(
        f.app.chrome().live().clone(),
        Live::Offline(Offline::Unauthorized)
    );
    assert_eq!(f.app.chrome().server_api(), None);
}

#[test]
fn a_change_reloads_and_highlights_nothing() {
    let mut f = fixture();
    let action = on_live(&mut f.app, LiveEvent::Changed, 1);
    assert_eq!(action, LiveAction::Reload);
    f.app.apply_changes(u64::MAX, Instant::now());
    assert!(f.app.chrome().status().is_none());
    assert_eq!(f.app.next_expiry(Instant::now()), None);
}

#[test]
fn a_task_change_reloads_and_waits_for_its_reload_to_highlight() {
    let mut f = fixture();
    let change = TaskChange {
        id: f.late,
        project_id: f.nudo,
        kind: ChangeKind::Updated,
    };
    let action = on_live(&mut f.app, LiveEvent::Task(change), 3);
    assert_eq!(action, LiveAction::Reload);
    f.app.apply_changes(2, Instant::now());
    assert!(
        !f.app.is_highlighted(f.late),
        "an older reload may not show it"
    );
    f.app.apply_changes(3, Instant::now());
    assert!(f.app.is_highlighted(f.late));
}

#[test]
fn only_left_clicks_drags_and_the_wheel_count() {
    let now = Instant::now();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::ScrollUp,
        MouseEventKind::ScrollDown,
    ] {
        let event = mouse(kind, (3, 4));
        let read = msg::read(Event::Mouse(event), now, false);
        assert_eq!(read, Read::Msg(Msg::Mouse(event, now)), "{kind:?}");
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
        assert_eq!(msg::read(event, now, false), Read::Ignore, "{kind:?}");
    }
}

#[test]
fn a_pointer_move_counts_only_while_a_scrollbar_is_held() {
    let now = Instant::now();
    let event = mouse(MouseEventKind::Moved, (3, 4));
    assert_eq!(msg::read(Event::Mouse(event), now, false), Read::Ignore);
    assert_eq!(
        msg::read(Event::Mouse(event), now, true),
        Read::Msg(Msg::Mouse(event, now))
    );
    let right = mouse(MouseEventKind::Down(MouseButton::Right), (3, 4));
    assert_eq!(msg::read(Event::Mouse(right), now, true), Read::Ignore);
}

#[test]
fn pressed_keys_and_pastes_queue_and_the_rest_redraws() {
    let now = Instant::now();
    let press = key(KeyCode::Char('a'));
    assert_eq!(
        msg::read(Event::Key(press), now, false),
        Read::Msg(Msg::Key(press))
    );
    assert_eq!(
        msg::read(Event::Paste("text".into()), now, false),
        Read::Msg(Msg::Paste("text".into()))
    );
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        let other = KeyEvent { kind, ..press };
        assert_eq!(
            msg::read(Event::Key(other), now, false),
            Read::Redraw,
            "{kind:?}"
        );
    }
    assert_eq!(msg::read(Event::FocusGained, now, false), Read::Focused);
    for event in [Event::Resize(80, 24), Event::FocusLost] {
        assert_eq!(
            msg::read(event.clone(), now, false),
            Read::Redraw,
            "{event:?}"
        );
    }
}

#[test]
fn every_thread_in_the_background_sends_through_the_one_channel() {
    let background = Background::channel();
    let (worker, live, follow) = (
        background.sender(),
        background.sender(),
        background.sender(),
    );
    let identity = ProjectIdentity {
        aliases: Vec::new(),
        key: "/tmp/here".into(),
        name: "here".into(),
        kind: ProjectKind::Dir,
        root: "/tmp/here".into(),
    };
    worker.send(Response::Health(None).into()).unwrap();
    live.send(LiveEvent::Changed.into()).unwrap();
    follow.send(identity.clone().into()).unwrap();
    worker.send(Response::Gone.into()).unwrap();
    let got: Vec<BgMsg> = std::iter::from_fn(|| background.try_recv()).collect();
    assert!(
        matches!(
            &got[..],
            [
                BgMsg::Worker(Response::Health(None)),
                BgMsg::Live(LiveEvent::Changed),
                BgMsg::Follow(followed),
                BgMsg::Worker(Response::Gone),
            ] if *followed == identity
        ),
        "{got:?}"
    );
    // With every thread gone, the channel is only empty: the loop never waits on it.
    drop((worker, live, follow));
    assert!(background.try_recv().is_none());
    background.sender().send(LiveEvent::Changed.into()).unwrap();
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

    // A popup captures it, so that a click outside it closes it and the wheel moves
    // through it.
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    assert!(wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Loading);
    assert!(!wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Ready);
    f.app.handle_key(key(KeyCode::Esc));

    // The search, typed in the header, leaves the panels to the mouse.
    f.app.handle_key(key(KeyCode::Char('s')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert!(wants_mouse(&f.app));
    f.app.handle_key(key(KeyCode::Esc));

    // An input in the footer captures it, for a click on its text and the new-task
    // buttons (ADR 0042, 0130).
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert!(wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Loading);
    assert!(!wants_mouse(&f.app));
    f.app.set_load_state(LoadState::Ready);
    f.app.handle_key(key(KeyCode::Esc));

    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert!(wants_mouse(&f.app));
}

#[test]
fn the_sidebar_shows_in_its_column_or_over_everything_while_focused() {
    let (wide, narrow) = (SIDEBAR_MIN_WIDTH + 40, SIDEBAR_MIN_WIDTH - 1);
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
        assert_eq!(f.app.chrome().sidebar_fits(), width == wide);
        assert_eq!(
            sidebar_visible(&f.app),
            visible,
            "width {width}, shown {shown}, {focus:?}"
        );
    }
}

#[test]
fn a_restart_waiting_for_the_server_settings_wakes_the_loop() {
    let waiting = Timers {
        restart: Some(ms(40)),
        ..idle()
    };
    assert_eq!(waiting.wait(), ms(40));
}

#[test]
fn the_colour_check_doubles_with_each_late_answer_up_to_64_seconds_and_a_good_one_resets_it() {
    use crate::tui::shared::theme::{TerminalAnswer, Theme};
    let mut every = COLOUR_CHECK;
    let mut seen = Vec::new();
    for _ in 0..7 {
        every = colour_check_after(every, TerminalAnswer::Late);
        seen.push(every.as_secs());
    }
    assert_eq!(seen, [4, 8, 16, 32, 64, 64, 64]);
    assert_eq!(every, COLOUR_CHECK_MAX);
    // What says nothing about the terminal's speed leaves it as it is.
    assert_eq!(colour_check_after(every, TerminalAnswer::Garbled), every);
    assert_eq!(colour_check_after(every, TerminalAnswer::Silent), every);
    let good = TerminalAnswer::Colours(Theme::new(false, true));
    assert_eq!(colour_check_after(every, good), COLOUR_CHECK);
}

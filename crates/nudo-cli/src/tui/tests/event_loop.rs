//! The event loop over a real worker and server, with a fake terminal: what it draws, what
//! it asks the server and when, and what it does to the terminal.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use nudo_core::api::{ResolveRequest, SetStages};
use nudo_core::model::{Completion, NewTask, StageDef, TaskId};
use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::Event;

use super::fake_io::*;
use super::*;
use crate::client::{Client, NewComment};
use crate::error::Error;
use crate::tui::app::{REORDER_DEBOUNCE, SEARCH_DEBOUNCE};
use crate::tui::runtime::event_loop::RELOAD_DEBOUNCE;
use crate::tui::runtime::live::LiveEvent;
use crate::tui::runtime::msg::BgMsg;
use crate::tui::runtime::worker::Response;
use crate::tui::shared::factory_layout::FactoryLayout;
use crate::tui::shared::live::{ChangeKind, TaskChange};

#[test]
fn the_loop_loads_draws_captures_the_mouse_and_quits() {
    let s = session(&["buy milk", "walk the dog"]);
    let started = s.live_started.clone();
    let ran = s.run(vec![
        shows("buy milk"),
        shows("walk the dog"),
        until("the live stream", move |_| started.get()),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.mouse_changes, [true], "on once the data came");
    assert_eq!(ran.log.lock().unwrap()[..2], [Sent::FindHome, Sent::Load]);
    assert_eq!(ran.io.copied, Vec::<String>::new());
    assert_eq!(ran.io.states, []);
}

#[test]
fn the_live_stream_waits_for_the_first_answer() {
    let mut s = session(&["buy milk"]);
    let (release, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let inbox = s.inbox;
    s.worker.start(Arc::new(move |_| {
        let _ = gate.lock().unwrap().recv();
        Ok(Some(inbox))
    }));
    let (early, started) = (s.live_started.clone(), s.live_started.clone());
    let ran = s.run(vec![
        pause(Duration::from_millis(100)),
        act(move |_| {
            assert!(!early.get(), "the stream opened before the first answer");
            drop(release);
        }),
        until("the live stream", move |_| started.get()),
        shows("buy milk"),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_search_typed_in_one_go_goes_out_once() {
    let s = session(&["buy eggs", "walk the dog"]);
    let ran = s.run(vec![
        shows("walk the dog"),
        press('/'),
        press('e'),
        press('g'),
        press('g'),
        until("the results", |io| {
            io.screen.contains("buy eggs") && !io.screen.contains("walk the dog")
        }),
        pause(SEARCH_DEBOUNCE * 2),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(count(&ran.log, Sent::Search), 1);
}

#[test]
fn moves_with_j_go_out_as_one_write_once_they_stop() {
    let s = session(&["first task", "second task", "third task"]);
    let (client, inbox, log) = (s.client.clone(), s.inbox, s.log.clone());
    let ran = s.run(vec![
        shows("first task"),
        press('j'),
        press('j'),
        until("the task moved on screen", |io| {
            below(&io.screen, "third task", "first task")
        }),
        until("the write", move |_| count(&log, Sent::Effect) == 1),
        pause(REORDER_DEBOUNCE),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(count(&ran.log, Sent::Effect), 1);
    // `ctrl+c` waited for the write.
    let mut app = App::new(Some(inbox), day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    assert_eq!(titles(&app), ["second task", "first task", "third task"]);
}

#[test]
fn live_events_reload_once_per_burst_and_tell_the_connection() {
    let s = session(&["buy milk"]);
    let (client, inbox, started) = (s.client.clone(), s.inbox, s.live_started.clone());
    let live = s.live.clone();
    let send = move |event| live.send(event).unwrap();
    let send_burst = send.clone();
    let send_connected = send.clone();
    let send_offline = send.clone();
    let loads = Rc::new(Cell::new(0));
    let (set_loads, one_more, still_one_more) = (loads.clone(), loads.clone(), loads.clone());
    let (log, log_set, log_one, log_still) =
        (s.log.clone(), s.log.clone(), s.log.clone(), s.log.clone());
    let offline = Offline::Unreachable.label();
    let ran = s.run(vec![
        shows("buy milk"),
        until("the live stream", move |_| started.get()),
        act(move |_| {
            let task = add(&client, inbox, "from another client", "");
            send(LiveEvent::Task(TaskChange {
                id: task.id,
                project_id: inbox,
                kind: ChangeKind::Created,
            }));
        }),
        shows("from another client"),
        act(move |_| {
            set_loads.set(count(&log_set, Sent::Load));
            for _ in 0..10 {
                send_burst(LiveEvent::Changed);
            }
        }),
        until("the reload", move |_| {
            count(&log_one, Sent::Load) == one_more.get() + 1
        }),
        pause(RELOAD_DEBOUNCE * 2),
        act(move |_| {
            let reloads = count(&log_still, Sent::Load) - still_one_more.get();
            assert_eq!(reloads, 1, "one reload for the burst");
        }),
        act(move |_| send_connected(LiveEvent::Connected)),
        until("the version asked", move |_| count(&log, Sent::Health) == 1),
        act(move |_| send_offline(LiveEvent::Disconnected(Offline::Unreachable))),
        shows(offline),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_new_day_reloads() {
    let s = session(&["buy milk"]);
    let (log, log_after) = (s.log.clone(), s.log.clone());
    let loads = Rc::new(Cell::new(0));
    let (set, before) = (loads.clone(), loads.clone());
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            set.set(count(&log, Sent::Load));
            io.today = day("2026-10-20");
        }),
        until("the reload", move |_| {
            count(&log_after, Sent::Load) > before.get()
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

/// A project with an open task, "over there", and the identity `--follow` reads for it.
fn elsewhere(client: &Client) -> ProjectIdentity {
    let identity = ProjectIdentity {
        aliases: Vec::new(),
        key: "/tmp/elsewhere".into(),
        name: "elsewhere".into(),
        kind: ProjectKind::Dir,
        root: "/tmp/elsewhere".into(),
    };
    let request = ResolveRequest {
        identity: identity.clone(),
        machine: "laptop".into(),
        create: true,
    };
    let project = client.init(&request).unwrap().project;
    add(client, project.id, "over there", "");
    identity
}

#[test]
fn a_place_followed_opens_its_project() {
    let s = session(&["buy milk"]);
    let old = add(&s.client, s.inbox, "done long ago", "");
    let long_ago = Completion {
        completed_at: Some(local_noon("2026-10-01")),
    };
    s.client.complete(old.id, Some(&long_ago)).unwrap();
    let identity = elsewhere(&s.client);
    let places = s.to_loop.clone();
    let (log, log_after) = (s.log.clone(), s.log.clone());
    let loads = Rc::new(Cell::new(0));
    let (set, before) = (loads.clone(), loads.clone());
    let ran = s.run(vec![
        shows("buy milk"),
        // Every completed task shown (today's and yesterday's, then all), which another
        // view has to load.
        press('c'),
        press('c'),
        shows("done long ago"),
        act(move |_| {
            set.set(count(&log, Sent::Load));
            places.send(identity.into()).unwrap();
        }),
        shows("over there"),
        until("the reload of the project", move |_| {
            count(&log_after, Sent::Load) > before.get()
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert!(!ran.io.screen.contains("buy milk"), "{}", ran.io.screen);
}

#[test]
fn a_terminal_that_turned_light_is_drawn_light_once_it_has_the_focus_back() {
    use crate::tui::shared::theme::Theme;
    let s = session(&["buy milk"]);
    let light = Theme::new(true, true).selection_bg();
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            assert!(!io.has_background(light), "light before the switch");
            io.terminal_theme = Some(Theme::new(true, true));
            io.then(vec![Event::FocusGained]);
        }),
        until("the light selection", move |io| io.has_background(light)),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_terminal_that_turned_light_is_drawn_light_after_a_while_without_input() {
    use crate::tui::shared::theme::Theme;
    let s = session(&["buy milk"]);
    let light = Theme::new(true, true).selection_bg();
    let ran = s.run(vec![
        shows("buy milk"),
        // No focus report: a multiplexer sends none to a pane in the background.
        act(|io| io.terminal_theme = Some(Theme::new(true, true))),
        until("the light selection", move |io| io.has_background(light)),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_themes_background_is_drawn_once_asked_for_and_the_terminals_comes_back() {
    use crate::tui::runtime::settings::Settings;
    use crate::tui::shared::theme::Theme;
    use nudo_core::config::{Background, Density};

    let loaded =
        || crate::theme::load(None, crate::theme::Source::Name("catppuccin-mocha")).unwrap();
    let detected = Theme::new(true, true).with_background((250, 250, 250));
    let own = Theme::for_terminal(detected, &loaded(), Background::Theme).selection_bg();
    let terminal = Theme::for_terminal(detected, &loaded(), Background::Terminal).selection_bg();
    assert_ne!(own, terminal);
    let s = session(&["buy milk"]);
    let to_loop = s.to_loop.clone();
    let settings = move |background| {
        BgMsg::Settings(Ok(Settings {
            density: Density::Compact,
            background,
            theme: Box::new(loaded()),
            icons: true,
            key_hints: true,
            top_margin: false,
            lang: None,
            author: String::new(),
            tab: Box::default(),
        }))
    };
    let (theme, back, recolour) = (
        settings(Background::Theme),
        settings(Background::Terminal),
        to_loop.clone(),
    );
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            io.terminal_theme = Some(detected);
            io.then(vec![Event::FocusGained]);
            to_loop.send(theme).unwrap();
        }),
        until("the theme's own surfaces", move |io| io.has_background(own)),
        // The terminal is asked again: it still says what it did, and nothing changes.
        act(move |io| io.then(vec![Event::FocusGained])),
        pause(Duration::from_millis(100)),
        act(move |io| assert!(io.has_background(own), "kept after a recolour")),
        act(move |_| recolour.send(back).unwrap()),
        until("the terminal's own surfaces", move |io| {
            io.has_background(terminal)
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_theme_under_the_selection_of_the_picker_is_drawn_and_kept_across_a_reload() {
    use crate::tui::runtime::settings::Settings;
    use crate::tui::shared::settings::{Entry, Snapshot, ThemeChoice};
    use crate::tui::shared::theme::Theme;
    use nudo_core::config::{Background, Density, Source};

    let load = |name: &str| crate::theme::load(None, crate::theme::Source::Name(name)).unwrap();
    let detected = Theme::new(true, true).with_background((250, 250, 250));
    let selection =
        |name| Theme::for_terminal(detected, &load(name), Background::Theme).popup_selection_bg();
    let (default, mocha) = (selection("default"), selection("catppuccin-mocha"));
    assert_ne!(default, mocha);
    let s = session(&["buy milk"]);
    let (to_loop, reload) = (s.to_loop.clone(), s.to_loop.clone());
    let settings = move || {
        let choice = |name: &str| ThemeChoice {
            name: name.into(),
            loaded: Some(load(name)),
        };
        BgMsg::Settings(Ok(Settings {
            density: Density::Compact,
            background: Background::Theme,
            theme: Box::new(load("default")),
            icons: true,
            key_hints: true,
            top_margin: false,
            lang: None,
            author: String::new(),
            tab: Box::new(Snapshot {
                editable: true,
                theme: Entry {
                    value: "default".into(),
                    source: Source::File,
                },
                themes: vec![choice("default"), choice("catppuccin-mocha")],
                ..Snapshot::default()
            }),
        }))
    };
    let (first, again) = (settings(), settings());
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            io.terminal_theme = Some(detected);
            io.then(vec![Event::FocusGained]);
            to_loop.send(first).unwrap();
        }),
        press('p'),
        press('1'),
        press_key(KeyCode::Down),
        until("the theme row", |io| {
            io.screen.contains("The colours of the TUI.")
        }),
        press_key(KeyCode::Enter),
        until("the selection of the list", move |io| {
            io.has_background(default)
        }),
        press_key(KeyCode::Down),
        until("the preview of the next theme", move |io| {
            io.has_background(mocha)
        }),
        // A reload of the same settings while the list is open leaves the preview.
        act(move |_| reload.send(again).unwrap()),
        pause(Duration::from_millis(100)),
        act(move |io| assert!(io.has_background(mocha), "kept across a reload")),
        press_key(KeyCode::Esc),
        until("the theme back", move |io| !io.has_background(mocha)),
        press('q'),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_late_answer_of_the_terminal_does_not_arrive_as_keys() {
    for bel in [false, true] {
        let s = session(&["buy milk"]);
        let mut script = vec![shows("buy milk")];
        script.extend(late_reply(bel));
        // Typed as keys, the answer would have opened "Go to project" and `q` would be
        // text in it.
        script.extend([pause(Duration::from_millis(300)), press('q')]);
        let ran = s.run(script);
        assert!(ran.result.is_ok(), "bel {bel}: {:?}", ran.result);
        assert_eq!(count(&ran.log, Sent::Load), 1, "no reload, bel {bel}");
    }
}

#[test]
fn a_real_key_after_a_start_that_is_no_answer_is_not_lost() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        Step::Event(Event::Key(alt(']'))),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_start_with_nothing_after_it_is_let_go_as_a_key() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        Step::Event(Event::Key(alt(']'))),
        pause(Duration::from_millis(300)),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_late_answer_does_not_stop_the_terminal_from_being_asked_when_the_focus_comes_back() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        act(|io| io.terminal_late = true),
        Step::Event(Event::FocusGained),
        until("the first question", |io| !io.terminal_asked.is_empty()),
        Step::Event(Event::FocusGained),
        until("the second question", |io| io.terminal_asked.len() >= 2),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(
        ran.io.terminal_asked[..2],
        [false, false],
        "asked for the focus"
    );
}

#[test]
fn a_late_answer_makes_the_idle_check_wait_longer() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        act(|io| io.terminal_late = true),
        until("the first idle question", |io| {
            !io.terminal_asked.is_empty()
        }),
        // The next is due 4 s after, not 2.
        pause(Duration::from_millis(2800)),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.terminal_asked, [true], "once");
}

#[test]
fn the_sidebar_shown_or_hidden_is_saved() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press('b'),
        until("the sidebar saved", |io| {
            io.states.len() == 1 && io.states[0].sidebar
        }),
        press('b'),
        until("the sidebar saved again", |io| {
            io.states.len() == 2 && !io.states[1].sidebar
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_layout_of_the_factory_chosen_is_saved() {
    let s = session(&["buy milk"]);
    // Only a project with stages of its own has a factory, which the inbox cannot have.
    let request = ResolveRequest {
        identity: ProjectIdentity {
            aliases: Vec::new(),
            key: "/tmp/factory".into(),
            name: "factory".into(),
            kind: nudo_core::model::ProjectKind::Git,
            root: "/tmp/factory".into(),
        },
        machine: "laptop".into(),
        create: true,
    };
    let project = s.client.init(&request).unwrap().project;
    let stages = [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat();
    let set = SetStages {
        stages,
        moves: std::collections::BTreeMap::new(),
    };
    s.client.set_stages(project.id, &set).unwrap();
    add(&s.client, project.id, "in the factory", "");
    let ran = s.run(vec![
        shows("buy milk"),
        // From the list to the sidebar, down to the project and back.
        press_key(KeyCode::Left),
        press_key(KeyCode::Down),
        shows("in the factory"),
        press_key(KeyCode::Right),
        press('F'),
        press_key(KeyCode::Down),
        press_key(KeyCode::Enter),
        until("the layout saved", |io| {
            (io.states.last()).is_some_and(|s| s.factory_layout == FactoryLayout::List && s.factory)
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_ids_shown_or_hidden_are_saved() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press('i'),
        until("the ids saved", |io| {
            io.states.len() == 1 && io.states[0].ids
        }),
        press('i'),
        until("the ids saved again", |io| {
            io.states.len() == 2 && !io.states[1].ids
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

/// A session whose inbox has `parent` with the subtask `child`.
fn with_a_subtask() -> (Session, TaskId) {
    let s = session(&[]);
    let parent = add(&s.client, s.inbox, "parent", "").id;
    let sub = NewTask {
        project_id: s.inbox,
        parent_id: Some(parent),
        title: "child".into(),
        ..Default::default()
    };
    s.client.add_task(&sub).unwrap();
    (s, parent)
}

#[test]
fn folding_a_parent_is_saved_and_unfolding_it_too() {
    let (s, parent) = with_a_subtask();
    let ran = s.run(vec![
        shows("child"),
        press(' '),
        until("the fold saved", |io| io.states.len() == 1),
        press(' '),
        until("the unfold saved", |io| io.states.len() == 2),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.states[0].folded, [parent]);
    assert_eq!(ran.io.states[1].folded, []);
}

#[test]
fn a_fold_made_in_the_turn_that_quits_is_saved() {
    let (s, parent) = with_a_subtask();
    let ran = s.run(vec![shows("child"), press(' '), press('q')]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.states.len(), 1);
    assert_eq!(ran.io.states[0].folded, [parent]);
}

#[test]
fn selecting_a_folded_subtask_saves_the_unfold() {
    let (s, parent) = with_a_subtask();
    let ran = s.run(vec![
        shows("child"),
        press(' '),
        press_key(KeyCode::Right),
        shows("SUBTASKS"),
        press_key(KeyCode::Down),
        press_key(KeyCode::Right),
        until("the unfold saved", |io| io.states.len() == 2),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.states[0].folded, [parent]);
    assert_eq!(ran.io.states[1].folded, []);
}

#[test]
fn saving_the_sidebar_keeps_the_folds() {
    let (s, parent) = with_a_subtask();
    let ran = s.run(vec![
        shows("child"),
        press(' '),
        until("the fold saved", |io| io.states.len() == 1),
        press('b'),
        until("the sidebar saved", |io| io.states.len() == 2),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert!(ran.io.states[1].sidebar);
    assert_eq!(ran.io.states[1].folded, [parent]);
}

#[test]
fn a_parent_remembered_as_folded_starts_folded() {
    let (mut s, parent) = with_a_subtask();
    s.app.set_folded([parent]);
    let ran = s.run(vec![shows("parent"), press('q')]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert!(!ran.io.screen.contains("child"), "{}", ran.io.screen);
    assert_eq!(ran.io.states, [], "what was loaded is not saved again");
}

#[test]
fn dragging_over_the_notes_copies_them() {
    let s = session(&[]);
    add(
        &s.client,
        s.inbox,
        "with notes",
        "alpha bravo charlie delta",
    );
    let ran = s.run(vec![
        shows("with notes"),
        press_key(KeyCode::Right),
        shows("alpha bravo charlie delta"),
        act(|io| {
            let from = spot(&io.screen, "alpha");
            let (column, row) = spot(&io.screen, "delta");
            let to = (column + 4, row);
            io.then(vec![
                Event::Mouse(mouse(MouseEventKind::Down(MouseButton::Left), from)),
                Event::Mouse(mouse(MouseEventKind::Drag(MouseButton::Left), to)),
                Event::Mouse(mouse(MouseEventKind::Up(MouseButton::Left), to)),
            ]);
        }),
        until("the copy", |io| !io.copied.is_empty()),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.copied, ["alpha bravo charlie delta"]);
}

/// The release of a press is lost, outside the window: the next move of the pointer lets
/// go of the columns.
#[test]
fn a_move_lets_go_of_the_columns_when_the_release_is_lost() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Left),
        shows("Upcoming"),
        act(|io| {
            let at = spot(&io.screen, "buy milk");
            io.then(vec![Event::Mouse(mouse(
                MouseEventKind::Down(MouseButton::Left),
                at,
            ))]);
        }),
        act(|io| {
            io.then(vec![Event::Mouse(mouse(MouseEventKind::Moved, (0, 0)))]);
        }),
        until("the sidebar to go", |io| !io.screen.contains("Upcoming")),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

/// Clicks the start of the text `text` on the screen the loop drew last.
fn click_on(text: &'static str) -> Step {
    act(move |io| {
        let at = spot(&io.screen, text);
        io.then(vec![
            Event::Mouse(mouse(MouseEventKind::Down(MouseButton::Left), at)),
            Event::Mouse(mouse(MouseEventKind::Up(MouseButton::Left), at)),
        ]);
    })
}

#[test]
fn a_click_on_a_web_link_opens_it_with_the_system_opener() {
    let s = session(&[]);
    add(
        &s.client,
        s.inbox,
        "with a link",
        "Read [the docs](https://example.com/docs).",
    );
    let ran = s.run(vec![
        shows("with a link"),
        press_key(KeyCode::Right),
        shows("Read the docs."),
        click_on("the docs"),
        until("the opener", |io| !io.opened.is_empty()),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.opened, ["https://example.com/docs"]);
    assert_eq!(ran.io.copied, Vec::<String>::new());
}

#[test]
fn an_opener_that_cannot_start_says_so_in_the_footer() {
    let s = session(&[]);
    add(
        &s.client,
        s.inbox,
        "with a link",
        "Read [the docs](https://example.com/docs).",
    );
    let ran = s.run(vec![
        shows("with a link"),
        press_key(KeyCode::Right),
        shows("Read the docs."),
        act(|io| io.opener_fails = true),
        click_on("the docs"),
        shows("Could not open the link"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.opened, Vec::<String>::new());
}

#[test]
fn notes_from_the_editor_are_saved_and_shown() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Right),
        act(|io| io.notes = Some("from the editor".into())),
        press('N'),
        shows("from the editor"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.notes, None, "the editor was opened");
    assert_eq!(count(&ran.log, Sent::Effect), 1);
}

#[test]
fn the_mouse_is_not_captured_while_the_editor_runs() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Right),
        act(|io| io.notes = Some("from the editor".into())),
        press('N'),
        shows("from the editor"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.mouse_in_the_editor, [false]);
}

#[test]
fn the_mouse_is_captured_again_once_back_from_the_editor() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Right),
        act(|io| io.notes = Some("from the editor".into())),
        press('N'),
        shows("from the editor"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.mouse_changes, [true, false, true]);
}

#[test]
fn a_comment_from_the_editor_is_saved_and_shown() {
    let s = session(&[]);
    let task = add(&s.client, s.inbox, "buy milk", "");
    s.client
        .add_comment(
            &task.id.to_string(),
            &NewComment::note("Diego", "first line\nsecond line"),
        )
        .unwrap();
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Right),
        shows("second line"),
        press_key(KeyCode::Down),
        act(|io| io.notes = Some("rewritten in the editor\n".into())),
        press('e'),
        shows("rewritten in the editor"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.notes, None, "the editor was opened");
    assert_eq!(ran.io.edited.len(), 1);
    assert!(matches!(ran.io.edited[0], InEditor::Comment(_)));
    assert_eq!(count(&ran.log, Sent::Effect), 1);
}

#[test]
fn a_failed_write_drops_the_keys_behind_it_and_says_so_on_the_way_out() {
    let s = session(&["buy milk"]);
    let (fail, answer) = (s.fail.clone(), s.answer_write.clone());
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |_| fail.store(true, Ordering::SeqCst)),
        press('x'),
        press('+'),
        interrupt(),
        // All three were read: the postpone and `ctrl+c` wait behind the toggle.
        act(move |_| answer.send(()).unwrap()),
    ]);
    let Err(Error::Terminal(why)) = &ran.result else {
        panic!("{:?}", ran.result);
    };
    assert_eq!(why.lines().next(), Some("no"));
    assert_eq!(
        why.lines().count(),
        2,
        "and that the second one never went: {why}"
    );
    assert_eq!(count(&ran.log, Sent::Effect), 1);
}

#[test]
fn pointer_moves_draw_nothing_and_a_resize_draws_once() {
    let s = session(&["buy milk"]);
    let draws = Rc::new(Cell::new(0));
    let (set, unchanged, once) = (draws.clone(), draws.clone(), draws.clone());
    let mut script = vec![
        shows("buy milk"),
        until("a quiet screen", |io| {
            io.last_draw.elapsed() >= Duration::from_millis(300)
        }),
        act(move |io| set.set(io.draws)),
    ];
    script.extend(
        (0..20).map(|column| Step::Event(Event::Mouse(mouse(MouseEventKind::Moved, (column, 5))))),
    );
    script.extend([
        pause(Duration::from_millis(100)),
        act(move |io| assert_eq!(io.draws, unchanged.get(), "a frame for pointer moves")),
        Step::Event(Event::Resize(WIDTH, HEIGHT)),
        until("a frame for the resize", move |io| {
            io.draws == once.get() + 1
        }),
        interrupt(),
    ]);
    let ran = s.run(script);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.draws, draws.get() + 1);
}

#[test]
fn keys_that_come_together_are_handled_before_the_next_frame() {
    let titles: Vec<String> = (1..=12).map(|n| format!("task {n:02}")).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    let s = session(&titles);
    let draws = Rc::new(Cell::new(0));
    let (set, before) = (draws.clone(), draws.clone());
    let mut script = vec![
        shows("task 12"),
        until("a quiet screen", |io| {
            io.last_draw.elapsed() >= Duration::from_millis(300)
        }),
        act(move |io| set.set(io.draws)),
    ];
    script.extend((0..10).map(|_| press_key(KeyCode::Down)));
    script.extend([
        until("a frame after the keys", move |io| io.draws > before.get()),
        pause(Duration::from_millis(100)),
        interrupt(),
    ]);
    let ran = s.run(script);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    // One frame for all of them. A thread held up past the frame budget may cut the batch,
    // but never into a frame per key.
    let frames = ran.io.draws - draws.get();
    assert!(frames <= 3, "{frames} frames for 10 keys");
}

#[test]
fn what_the_worker_the_live_stream_and_follow_send_together_shows_in_one_frame() {
    let s = session(&["buy milk"]);
    let identity = elsewhere(&s.client);
    let (fail, answer, log) = (s.fail.clone(), s.answer_write.clone(), s.log.clone());
    let to_loop = s.to_loop.clone();
    let draws = Rc::new(Cell::new(0));
    let (set, before) = (draws.clone(), draws.clone());
    let offline = Offline::Unreachable.label();
    let ran = s.run(vec![
        shows("buy milk"),
        // A write on its way, whose answer the worker holds back.
        act(move |_| fail.store(true, Ordering::SeqCst)),
        press('x'),
        until("the write", move |_| count(&log, Sent::Effect) == 1),
        act(move |io| {
            set.set(io.draws);
            let refused = Response::Done(Box::new(Err(Error::Invalid("refused".into()))));
            let offline = LiveEvent::Disconnected(Offline::Unreachable);
            for msg in [refused.into(), offline.into(), BgMsg::from(identity)] {
                to_loop.send(msg).unwrap();
            }
        }),
        until("the three of them on screen", move |io| {
            ["refused", &offline, "over there"]
                .iter()
                .all(|text| io.screen.contains(text))
        }),
        act(move |io| assert_eq!(io.draws, before.get() + 1, "in one frame")),
        // The answer the worker held back is for no write on its way any more.
        act(move |_| answer.send(()).unwrap()),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_worker_thread_ending_leaves_nothing_pending_and_says_so() {
    let s = session(&["buy milk"]);
    let stop = s.stop.clone();
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |_| stop.store(true, Ordering::SeqCst)),
        // A write, which the thread takes and leaves unanswered as it ends.
        press('x'),
        shows(fl!("tui-write-no-answer")),
        // It would wait for the write, if that were still on its way.
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn the_loop_ends_while_the_threads_in_the_background_can_still_send() {
    let s = session(&["buy milk"]);
    let started = s.live_started.clone();
    let follow = s.to_loop.clone();
    let ran = s.run(vec![
        shows("buy milk"),
        until("the live stream", move |_| started.get()),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    // Nobody listens any more, so they stop at their next send.
    assert!(follow.send(LiveEvent::Changed.into()).is_err());
}

#[test]
fn keys_typed_once_the_editor_opens_are_left_to_it() {
    let s = session(&["buy milk"]);
    let ran = s.run(vec![
        shows("buy milk"),
        press_key(KeyCode::Right),
        act(|io| io.notes = Some("from the editor".into())),
        // Typed in one go: the loop reads a key at a time, so the editor opens before the
        // key after `N` is read.
        press('N'),
        press('j'),
        shows("from the editor"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.notes, None, "the editor was opened");
    assert_eq!(
        ran.io.typed_in_the_editor,
        [Event::Key(key(KeyCode::Char('j')))]
    );
}

#[test]
fn reloaded_settings_change_the_density_and_a_failed_reload_changes_nothing() {
    use crate::tui::runtime::settings::Settings;
    use nudo_core::config::Density;
    use std::cell::RefCell;

    let s = session(&["buy milk", "walk the dog"]);
    let to_loop = s.to_loop.clone();
    let compact = Rc::new(RefCell::new(String::new()));
    let comfortable = Rc::new(RefCell::new(String::new()));
    let (c1, c2, c3) = (compact.clone(), compact.clone(), compact.clone());
    let (k1, k2) = (comfortable.clone(), comfortable.clone());
    let (first, second) = (to_loop.clone(), to_loop);
    let ran = s.run(vec![
        shows("walk the dog"),
        act(move |io| {
            *c1.borrow_mut() = io.screen.clone();
            first
                .send(BgMsg::Settings(Ok(Settings {
                    density: Density::Comfortable,
                    background: nudo_core::config::Background::Terminal,
                    theme: Box::new(
                        crate::theme::load(None, crate::theme::Source::Name("default")).unwrap(),
                    ),
                    icons: true,
                    key_hints: true,
                    top_margin: false,
                    lang: None,
                    author: String::new(),
                    tab: Box::default(),
                })))
                .unwrap();
        }),
        until("the new density", move |io| io.screen != *c2.borrow()),
        act(move |io| {
            *k1.borrow_mut() = io.screen.clone();
            second.send(BgMsg::Settings(Err("boom".into()))).unwrap();
        }),
        shows(fl!("tui-settings-reload-failed", error = "boom")),
        act(move |io| {
            let rows = |screen: &str| screen.lines().take(6).collect::<Vec<_>>().join("\n");
            assert_eq!(
                rows(&io.screen),
                rows(&k2.borrow()),
                "the rows did not move"
            );
            assert_ne!(rows(&io.screen), rows(&c3.borrow()), "still comfortable");
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn reloaded_settings_turn_the_icons_on_and_off_and_feed_the_settings_tab() {
    use crate::tui::runtime::settings::Settings;
    use crate::tui::shared::settings::{Entry, Snapshot};
    use crate::tui::view::icons;
    use nudo_core::config::{Density, Source};

    let s = session(&["buy milk"]);
    let to_loop = s.to_loop.clone();
    let (on, off, tab) = (to_loop.clone(), to_loop.clone(), to_loop);
    let settings = |icons, theme: &str| {
        BgMsg::Settings(Ok(Settings {
            density: Density::Compact,
            background: nudo_core::config::Background::Terminal,
            theme: Box::new(
                crate::theme::load(None, crate::theme::Source::Name("default")).unwrap(),
            ),
            icons,
            key_hints: true,
            top_margin: false,
            lang: None,
            author: String::new(),
            tab: Box::new(Snapshot {
                editable: true,
                theme: Entry {
                    value: theme.into(),
                    source: Source::File,
                },
                themes: vec![theme.into()],
                ..Snapshot::default()
            }),
        }))
    };
    let (with, without, shown) = (
        settings(true, "default"),
        settings(false, "default"),
        settings(false, "midnight"),
    );
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |_| on.send(with).unwrap()),
        until("the icons", |io| io.screen.contains(icons::GEAR)),
        act(move |_| off.send(without).unwrap()),
        until("no icons", |io| !io.screen.contains(icons::GEAR)),
        act(move |_| tab.send(shown).unwrap()),
        press('p'),
        shows("midnight"),
        press('q'),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_reloaded_theme_restyles_the_screen_and_a_failed_reload_keeps_it() {
    use crate::tui::runtime::settings::Settings;
    use nudo_core::config::Density;
    use ratatui::style::Color;

    let dir = std::env::temp_dir().join(format!("nudo-reload-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("red.toml"),
        "extends = \"default\"\n[palette]\naccent = \"magenta\"\n",
    )
    .unwrap();
    let theme = crate::theme::load(Some(&dir), crate::theme::Source::Name("red")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let before = crate::tui::shared::theme::Theme::default().accent();
    assert_ne!(before, Color::Magenta);

    let s = session(&["buy milk"]);
    let to_loop = s.to_loop.clone();
    let (first, second) = (to_loop.clone(), to_loop);
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            assert!(io.draws_in(before) && !io.draws_in(Color::Magenta));
            first
                .send(BgMsg::Settings(Ok(Settings {
                    density: Density::Comfortable,
                    background: nudo_core::config::Background::Terminal,
                    theme: Box::new(theme),
                    icons: true,
                    key_hints: true,
                    top_margin: false,
                    lang: None,
                    author: String::new(),
                    tab: Box::default(),
                })))
                .unwrap();
        }),
        until("the new theme", |io| io.draws_in(Color::Magenta)),
        act(move |io| {
            assert!(!io.draws_in(before), "the old accent is gone");
            second.send(BgMsg::Settings(Err("boom".into()))).unwrap();
        }),
        shows(fl!("tui-settings-reload-failed", error = "boom")),
        act(move |io| {
            assert!(io.draws_in(Color::Magenta), "the theme stays");
            assert!(!io.draws_in(before), "the default accent did not come back");
        }),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_reloaded_author_signs_the_next_comment() {
    use crate::tui::runtime::settings::Settings;
    use nudo_core::config::Density;

    let s = session(&[]);
    let client = s.client.clone();
    let to_loop = s.to_loop.clone();
    let before = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let seen = before.clone();
    let task = add(&client, s.inbox, "buy milk", "");
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            *before.borrow_mut() = io.screen.clone();
            to_loop
                .send(BgMsg::Settings(Ok(Settings {
                    density: Density::Comfortable,
                    background: nudo_core::config::Background::Terminal,
                    theme: Box::new(
                        crate::theme::load(None, crate::theme::Source::Name("default")).unwrap(),
                    ),
                    icons: true,
                    key_hints: true,
                    top_margin: false,
                    lang: None,
                    author: "Grace".into(),
                    tab: Box::default(),
                })))
                .unwrap();
        }),
        // The density changes the screen, which says the message has been taken in.
        until("the settings", move |io| io.screen != *seen.borrow()),
        press('C'),
        press('h'),
        press('i'),
        press_key(KeyCode::Enter),
        until("the comment is saved", {
            let client = client.clone();
            let id = task.id.to_string();
            move |_| client.task(&id).is_ok_and(|t| !t.comments.is_empty())
        }),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    let comments = client.task(&task.id.to_string()).unwrap().comments;
    assert_eq!(comments[0].author, "Grace");
}

#[test]
fn reloaded_settings_turn_the_key_hints_off() {
    use crate::tui::runtime::settings::Settings;
    use nudo_core::config::Density;

    let s = session(&["buy milk"]);
    let to_loop = s.to_loop.clone();
    let ran = s.run(vec![
        shows("buy milk"),
        act(move |io| {
            assert!(io.screen.contains("? help"), "the hints start shown");
            to_loop
                .send(BgMsg::Settings(Ok(Settings {
                    density: Density::Compact,
                    background: nudo_core::config::Background::Terminal,
                    theme: Box::new(
                        crate::theme::load(None, crate::theme::Source::Name("default")).unwrap(),
                    ),
                    icons: false,
                    key_hints: false,
                    top_margin: false,
                    lang: None,
                    author: String::new(),
                    tab: Box::default(),
                })))
                .unwrap();
        }),
        until("the hints go", |io| !io.screen.contains("? help")),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
}

#[test]
fn a_check_for_a_newer_version_is_started_once_while_it_is_on_its_way() {
    use crate::install_channel::Channel;
    use crate::tui::runtime::update_check::UpdateCheck;
    use crate::tui::shared::update::Update;

    let mut s = session(&["buy milk"]);
    s.app
        .set_update(Update::new(String::new(), 1_000, Some(Channel::Homebrew)));
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = asked.clone();
    s.update_check = Some(UpdateCheck::new(
        move || {
            counted.fetch_add(1, Ordering::SeqCst);
            // Longer than several turns of the loop, which wakes every 200 ms at most.
            std::thread::sleep(Duration::from_millis(700));
            Some("99.9.9".into())
        },
        || 1_900_000_000,
    ));
    let ran = s.run(vec![
        shows("↑ v99.9.9"),
        pause(Duration::from_millis(500)),
        press('q'),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    assert_eq!(ran.app.update().checked_at(), 1_900_000_000);
}

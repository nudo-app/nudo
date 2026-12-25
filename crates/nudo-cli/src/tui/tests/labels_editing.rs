//! Putting labels on a task and taking them off: `L` (or `l` with the open task in focus)
//! opens a picker of its project's labels,
//! a click on a pill in the detail takes that label off, and `u` takes either back.

use std::ops::Range;
use std::sync::mpsc;

use unicode_width::UnicodeWidthStr;

use nudo_core::model::{Rgb, TaskPatch};

use super::labels::give_labels;
use super::undo::{Server, press_u, run, server, status};
use super::*;
use crate::tui::runtime::effect::{EffectResult, LabelChoices};
use crate::tui::runtime::live::{self, LiveEvent};
use crate::tui::runtime::write::{self, PendingWrite};
use crate::tui::shared::live::{ChangeKind, TaskChange};
use crate::tui::shared::undo::Undo;

fn rgb(hex: &str) -> Rgb {
    hex.parse().unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_string()).collect()
}

/// The rows of the label picker open over the panels, as it shows them.
fn picker_rows(app: &App) -> Vec<String> {
    match app.modal() {
        Modal::Labels(picker) => picker.shown(),
        other => panic!("no label picker open: {other:?}"),
    }
}

/// Presses `L` on the selected task, and answers the effect it asks for with `labels` as
/// the labels of its project, as the worker does.
fn open_picker(app: &mut App, labels: &[(&str, &str)]) {
    let effect = app
        .handle_key(key(KeyCode::Char('L')))
        .expect("`L` asks for the labels");
    let Effect::AskLabels { ids, .. } = &effect else {
        panic!("{effect:?}");
    };
    let pending = write::begin(app, &effect);
    answer(app, &pending, ids[0], labels);
}

/// Hands the app `labels` for the task `task`, as the worker answers an effect that asks
/// for them, `pending` being what the app noted of it as it went out.
fn answer(app: &mut App, pending: &PendingWrite, task: TaskId, labels: &[(&str, &str)]) {
    let choices = LabelChoices {
        tasks: vec![task],
        labels: labels
            .iter()
            .map(|(name, color)| ((*name).to_string(), rgb(color)))
            .collect(),
    };
    let result = EffectResult {
        pick_labels: Some(choices),
        ..Default::default()
    };
    assert!(write::finish(app, pending, Ok(result), false).is_none());
}

#[test]
fn shift_l_asks_for_the_labels_of_the_task_s_project() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('L'))),
        Some(Effect::AskLabels {
            ids: vec![f.today],
            project: f.nudo
        })
    );
    // Only listing them, it writes nothing, but it waits for the writes before it.
    assert!(
        !Effect::AskLabels {
            ids: vec![f.today],
            project: f.nudo
        }
        .writes()
    );
    assert!(f.app.key_may_write(key(KeyCode::Char('L'))));
}

#[test]
fn shift_l_acts_on_the_highlighted_subtask_and_does_nothing_in_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(
        f.press(KeyCode::Char('L')),
        Some(Effect::AskLabels {
            ids: vec![f.child],
            project: f.nudo
        })
    );
    f.focus(Focus::Sidebar);
    assert_eq!(f.press(KeyCode::Char('L')), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn l_with_the_open_task_in_focus_chooses_its_labels() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(
        f.press(KeyCode::Char('l')),
        Some(Effect::AskLabels {
            ids: vec![f.today],
            project: f.nudo
        })
    );
    // With the list in focus, `l` filters the list instead.
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(f.press(KeyCode::Char('l')), None);
    assert!(matches!(f.app.modal(), Modal::Labels(_)));
}

#[test]
fn l_on_the_open_task_acts_on_the_highlighted_subtask_as_shift_l_does() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(
        f.press(KeyCode::Char('l')),
        Some(Effect::AskLabels {
            ids: vec![f.child],
            project: f.nudo
        })
    );
}

#[test]
fn l_on_the_open_task_waits_for_the_writes_before_it_as_shift_l_does() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    // In the list it only opens the filter, which reads nothing a write could change.
    assert!(!f.app.key_may_write(key(KeyCode::Char('l'))));
    f.focus(Focus::Detail);
    assert!(f.app.key_may_write(key(KeyCode::Char('l'))));
    assert!(f.app.key_may_write(key(KeyCode::Char('L'))));
}

#[test]
fn the_picker_opens_with_the_task_s_labels_checked_and_saves_the_change() {
    let mut f = fixture();
    give_labels(&mut f.app, f.today, &[("bug", "d93f0b")]);
    select(&mut f.app, f.today);
    open_picker(&mut f.app, &[("bug", "d93f0b"), ("type/ui", "fbca04")]);
    assert_eq!(picker_rows(&f.app), ["[x] bug", "[ ] type/ui"]);
    let screen = f.screen();
    assert!(screen.contains(&fl!("tui-labels-heading")), "{screen}");
    assert!(screen.contains("due today"), "{screen}");
    assert!(screen.contains("✓  bug"), "{screen}");

    // Only `enter` may write.
    assert!(!f.app.key_may_write(key(KeyCode::Char(' '))));
    assert!(f.app.key_may_write(key(KeyCode::Enter)));
    assert_eq!(f.press(KeyCode::Down), None);
    assert_eq!(f.press(KeyCode::Char(' ')), None);
    assert_eq!(f.press(KeyCode::Down), None);
    assert_eq!(f.press(KeyCode::Char(' ')), None);
    let before = f.app.task(f.today).cloned();
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SetLabels {
            id: f.today,
            add: names(&["type/ui"]),
            remove: names(&["bug"]),
            before,
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_picker_that_changes_nothing_sends_nothing() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    open_picker(&mut f.app, &[("bug", "d93f0b")]);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);

    open_picker(&mut f.app, &[("bug", "d93f0b")]);
    f.press(KeyCode::Down);
    f.press(KeyCode::Char(' '));
    assert_eq!(picker_rows(&f.app), ["[x] bug"]);
    assert_eq!(f.press(KeyCode::Esc), None, "esc drops what was checked");
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn typing_a_new_name_and_enter_creates_the_label() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    open_picker(&mut f.app, &[]);
    assert!(f.screen().contains("No labels in this project yet"));
    type_text(&mut f.app, "priority: high");
    assert_eq!(picker_rows(&f.app), ["+ priority: high"]);
    assert!(f.screen().contains("Create “priority: high”"));
    let Some(Effect::SetLabels { add, remove, .. }) = f.press(KeyCode::Enter) else {
        panic!("no labels saved");
    };
    assert_eq!((add, remove), (names(&["priority: high"]), Vec::new()));
}

#[test]
fn the_picker_does_not_open_once_the_user_moved_on() {
    let mut f = fixture();
    let ask = |f: &mut Fixture| {
        select(&mut f.app, f.today);
        let asked = f.press(KeyCode::Char('L')).unwrap();
        write::begin(&mut f.app, &asked)
    };
    let pending = ask(&mut f);
    f.press(KeyCode::Down);
    answer(&mut f.app, &pending, f.today, &[("bug", "d93f0b")]);
    assert_eq!(*f.app.modal(), Modal::None);

    // Nor over something else, nor for a task that is gone.
    let pending = ask(&mut f);
    f.press(KeyCode::Char('?'));
    answer(&mut f.app, &pending, f.today, &[("bug", "d93f0b")]);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    f.press(KeyCode::Esc);
    answer(&mut f.app, &pending, TaskId::now_v7(), &[("bug", "d93f0b")]);
    assert_eq!(*f.app.modal(), Modal::None);
    // Where nothing stood in its way, it opens.
    answer(&mut f.app, &pending, f.today, &[("bug", "d93f0b")]);
    assert_eq!(picker_rows(&f.app), ["[ ] bug"]);
}

/// The detail of `due today` open beside the list, with the labels `bug` and `type/ui`.
fn detail_with_labels(f: &mut Fixture) -> String {
    give_labels(
        &mut f.app,
        f.today,
        &[("bug", "d93f0b"), ("type/ui", "fbca04")],
    );
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
    f.screen()
}

/// Where `text` starts on `screen` within `columns`, as (column, row): the first row that
/// has it there. A wide character counts as the two cells it takes.
pub(super) fn spot_in(screen: &str, text: &str, columns: Range<u16>) -> (u16, u16) {
    screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            line.match_indices(text).find_map(|(at, _)| {
                let column = u16::try_from(line[..at].width()).unwrap();
                columns
                    .contains(&column)
                    .then(|| (column, u16::try_from(row).unwrap()))
            })
        })
        .unwrap_or_else(|| panic!("no {text} in columns {columns:?} of:\n{screen}"))
}

/// Where `text` is in the detail of the last frame.
fn in_detail(app: &App, screen: &str, text: &str) -> (u16, u16) {
    let detail = app.frame_map().detail().expect("the detail drawn").area;
    spot_in(screen, text, detail.x..detail.right())
}

/// Where `text` is in the list of the last frame.
fn in_list(app: &App, screen: &str, text: &str) -> (u16, u16) {
    let list = app
        .frame_map()
        .list
        .as_ref()
        .expect("the list drawn")
        .rows
        .area;
    spot_in(screen, text, list.x..list.right())
}

/// The effect that takes `name` off the task `id`.
fn removing(f: &Fixture, id: TaskId, name: &str) -> Effect {
    Effect::set_labels(&f.app, id, Vec::new(), names(&[name]))
}

#[test]
fn a_click_on_a_label_s_pill_in_the_detail_takes_it_off() {
    let mut f = Fixture::standard().with_size(127, 24).build();
    let screen = detail_with_labels(&mut f);
    let (x, y) = in_detail(&f.app, &screen, "type/ui");
    assert_eq!(
        click(&mut f.app, (x, y)),
        Some(removing(&f, f.today, "type/ui"))
    );
    assert_eq!(f.app.focus(), Focus::Detail);
    // The box around the name counts as the pill; the space between two pills does not.
    assert_eq!(
        click(&mut f.app, (x + 7, y)),
        Some(removing(&f, f.today, "type/ui"))
    );
    assert_eq!(
        click(&mut f.app, (x - 1, y)),
        Some(removing(&f, f.today, "type/ui"))
    );
    assert_eq!(click(&mut f.app, (x - 2, y)), None);
    assert_eq!(
        click(&mut f.app, (x - 3, y)),
        Some(removing(&f, f.today, "bug"))
    );
}

#[test]
fn left_after_clicking_a_label_s_pill_back_in_a_subtask_goes_to_its_parent() {
    let mut f = Fixture::standard().with_size(180, 24).build();
    give_labels(&mut f.app, f.child, &[("bug", "d93f0b")]);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Down);
    f.press(KeyCode::Right);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    // An empty spot of the list: the focus goes there and the open task stays.
    f.screen();
    let list = f
        .app
        .frame_map()
        .list
        .as_ref()
        .expect("the list drawn")
        .rows
        .area;
    click(&mut f.app, (list.x + 2, list.bottom() - 2));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    let screen = f.screen();
    // The panel of the subtask: its parent's, beside it, shows the label too.
    let area = f.app.frame_map().details.last().unwrap().area;
    let at = spot_in(&screen, "bug", area.x..area.right());
    assert_eq!(click(&mut f.app, at), Some(removing(&f, f.child, "bug")));
    assert_eq!(f.app.focus(), Focus::Detail);

    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn with_round_caps_a_click_on_a_cap_takes_the_label_off_too() {
    let mut f = Fixture::standard().with_size(127, 24).with_icons().build();
    let screen = detail_with_labels(&mut f);
    // The left cap of `bug` is right before its name.
    let (x, y) = in_detail(&f.app, &screen, "bug");
    assert_eq!(
        click(&mut f.app, (x - 1, y)),
        Some(removing(&f, f.today, "bug"))
    );
}

#[test]
fn a_click_on_a_label_in_the_list_only_selects_the_task() {
    let mut f = Fixture::standard().with_size(127, 24).build();
    let screen = detail_with_labels(&mut f);
    select(&mut f.app, f.late);
    let (x, y) = in_list(&f.app, &screen, "bug");
    assert_eq!(click(&mut f.app, (x, y)), None);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

/// A session over the server, on its first project, where tasks with no date show.
fn on_project(s: &Server) -> App {
    let mut app = App::new(Some(s.project.id), day(TODAY), "test".into());
    crate::tui::load(&s.client, &mut app).unwrap();
    app
}

fn label_names(s: &Server, id: TaskId) -> Vec<String> {
    s.task(id).labels.into_iter().map(|l| l.name).collect()
}

#[test]
fn labels_chosen_in_the_picker_are_saved_and_u_takes_them_back() {
    let s = server();
    let other = s.add("has bug");
    let patch = TaskPatch {
        add_labels: names(&["bug"]),
        ..Default::default()
    };
    s.client.edit_task(&other.id.to_string(), &patch).unwrap();
    let task = s.add("tag me");
    let mut app = on_project(&s);
    select(&mut app, task.id);

    let asked = app.handle_key(key(KeyCode::Char('L'))).unwrap();
    run(&s, &mut app, |_| asked);
    assert_eq!(picker_rows(&app), ["[ ] bug"]);
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Char(' ')));
    type_text(&mut app, "wip");
    let save = app.handle_key(key(KeyCode::Enter)).unwrap();
    run(&s, &mut app, |_| save);
    assert_eq!(label_names(&s, task.id), ["bug", "wip"]);
    assert_eq!(status(&app), ("Labels saved, u to undo", false));
    assert_eq!(
        app.session().undo().last(),
        Some(&Undo::Labels {
            id: task.id,
            add: Vec::new(),
            remove: names(&["bug", "wip"]),
        })
    );
    // The new label is listed from now on, in the server's color for it.
    let asked = app.handle_key(key(KeyCode::Char('L'))).unwrap();
    run(&s, &mut app, |_| asked);
    assert_eq!(picker_rows(&app), ["[x] bug", "[x] wip"]);
    app.handle_key(key(KeyCode::Esc));

    press_u(&s, &mut app);
    assert_eq!(label_names(&s, task.id), Vec::<String>::new());
    assert_eq!(status(&app), ("Undone: labels", false));
}

#[test]
fn a_label_clicked_off_comes_back_with_u() {
    let s = server();
    let task = s.add("tagged");
    let patch = TaskPatch {
        add_labels: names(&["bug", "ui"]),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();
    let mut app = on_project(&s);
    select(&mut app, task.id);
    app.handle_key(key(KeyCode::Right));
    let screen = render(&mut app, 127, 24);
    let (x, y) = in_detail(&app, &screen, " ui ");
    let removed = click(&mut app, (x + 1, y)).expect("a click on the pill");
    run(&s, &mut app, |_| removed);
    assert_eq!(label_names(&s, task.id), ["bug"]);
    assert_eq!(status(&app), ("Removed label ui, u to undo", false));
    assert!(!render(&mut app, 127, 24).contains(" ui "));

    press_u(&s, &mut app);
    assert_eq!(label_names(&s, task.id), ["bug", "ui"]);
}

#[test]
fn a_label_the_task_already_has_changes_nothing_and_tells_nothing() {
    let s = server();
    let task = s.add("tagged");
    let patch = TaskPatch {
        add_labels: names(&["bug"]),
        ..Default::default()
    };
    s.client.edit_task(&task.id.to_string(), &patch).unwrap();
    let mut app = on_project(&s);
    let undo = app.session().undo().len();
    run(&s, &mut app, |app| {
        Effect::set_labels(app, task.id, names(&["BUG"]), Vec::new())
    });
    assert_eq!(label_names(&s, task.id), ["bug"]);
    assert_eq!(app.session().undo().len(), undo, "nothing to take back");
    assert!(app.chrome().status().is_none());
}

#[test]
fn labels_another_client_puts_on_show_once_its_change_comes() {
    let s = server();
    let task = s.add("shared");
    let mut app = on_project(&s);
    let (tx, events) = mpsc::channel();
    live::spawn(
        s.client.server().to_string(),
        None,
        s.client.session_id(),
        tx,
    );
    let next = || -> LiveEvent { events.recv_timeout(Duration::from_secs(5)).unwrap() };
    assert_eq!(next(), LiveEvent::Connected);
    assert_eq!(next(), LiveEvent::Changed);

    let patch = TaskPatch {
        add_labels: names(&["from elsewhere"]),
        ..Default::default()
    };
    let other = s.client.as_another_session();
    other.edit_task(&task.id.to_string(), &patch).unwrap();
    assert_eq!(
        next(),
        LiveEvent::Task(TaskChange {
            id: task.id,
            project_id: task.project_id,
            kind: ChangeKind::Updated,
        })
    );
    // The reload that the change asks for brings the label, in the list and the detail.
    crate::tui::load(&s.client, &mut app).unwrap();
    select(&mut app, task.id);
    app.handle_key(key(KeyCode::Right));
    let screen = render(&mut app, 127, 24);
    assert_eq!(screen.matches("from elsewhere").count(), 2, "{screen}");
}

#[test]
fn a_click_on_a_label_s_pill_beside_the_title_takes_it_off() {
    use nudo_core::config::Density;

    let mut f = Fixture::standard().with_size(127, 24).build();
    f.app.set_density(Density::Comfortable);
    let screen = detail_with_labels(&mut f);
    let (x, y) = in_detail(&f.app, &screen, "type/ui");
    let (title_x, title_y) = in_detail(&f.app, &screen, "due today");
    assert_eq!(y, title_y, "{screen}");
    assert!(x > title_x);
    assert_eq!(
        click(&mut f.app, (x, y)),
        Some(removing(&f, f.today, "type/ui"))
    );
    assert_eq!(
        click(&mut f.app, (x - 3, y)),
        Some(removing(&f, f.today, "bug"))
    );
}

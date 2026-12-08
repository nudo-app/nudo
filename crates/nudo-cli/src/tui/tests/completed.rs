use super::*;
use crate::tui::app::frame_map::HeaderButton;

#[test]
fn completed_tasks_show_on_request() {
    let mut f = fixture();
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Completed)
    );
    // Today's and yesterday's are loaded already; all of them need the older ones.
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Completed, 1)));
}

#[test]
fn todays_work_shows_by_default() {
    let mut f = fixture_with_recent_work();
    assert_eq!(f.app.list().done(), CompletedFilter::DEFAULT);
    assert_eq!(CompletedFilter::DEFAULT, CompletedFilter::Today);
    // The starting project: today's work in its own section, and nothing of yesterday's.
    assert_eq!(titles(&f.app)[1..3], ["due today", "  a subtask"]);
    assert!(titles(&f.app).contains(&"done here today".to_string()));
    assert_eq!(
        sections(&f.app).last(),
        Some(&(SectionKey::CompletedToday, 1))
    );
    assert!(!titles(&f.app).contains(&"done here yesterday".to_string()));

    // `c` adds yesterday's, last.
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Yesterday, 1)));
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Completed)
    );

    // Today lists all of yesterday's work, whatever its due date; Upcoming none.
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Yesterday, 2)));
    f.app.handle_key(key(KeyCode::Char('2')));
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Yesterday)
    );
}

#[test]
fn c_cycles_through_completed_tasks() {
    use SectionKey::{Completed, CompletedToday, Yesterday};

    let mut f = fixture_with_recent_work();
    let done_sections = |app: &App| {
        let keys: Vec<SectionKey> = sections(app)
            .into_iter()
            .map(|(k, _)| k)
            .filter(|k| {
                matches!(
                    k,
                    SectionKey::CompletedToday | SectionKey::Yesterday | SectionKey::Completed
                )
            })
            .collect();
        keys
    };
    assert_eq!(done_sections(&f.app), [CompletedToday]);
    assert!(render(&mut f.app, 60, 30).contains("done: today"));
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(done_sections(&f.app), [CompletedToday, Yesterday]);
    assert!(render(&mut f.app, 60, 30).contains("done: today/yesterday"));
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(
        done_sections(&f.app),
        [CompletedToday, Yesterday, Completed]
    );
    assert!(render(&mut f.app, 60, 30).contains("done: all"));
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert_eq!(done_sections(&f.app), []);
    // Hidden, the header says nothing of completed tasks.
    assert!(!render(&mut f.app, 60, 30).contains("done:"));
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Today);
    assert_eq!(done_sections(&f.app), [CompletedToday]);
}

#[test]
fn c_goes_through_every_step_even_those_that_change_nothing() {
    use CompletedFilter::{All, Hidden, Recent, Today};

    // Nothing done today or yesterday: only "all" shows a completed task, yet every step
    // comes, as an empty list says as much as a full one.
    let mut f = fixture();
    let mut seen = Vec::new();
    for _ in 0..4 {
        assert!(f.app.cycle_done());
        seen.push(f.app.list().done());
    }
    assert_eq!(seen, [Recent, All, Hidden, Today]);

    // No completed task at all: still every step.
    let mut f = fixture();
    let open: Vec<Task> = f
        .app
        .data()
        .tasks()
        .iter()
        .filter(|t| !t.is_completed())
        .cloned()
        .collect();
    set_tasks(&mut f.app, open);
    let mut seen = Vec::new();
    for _ in 0..4 {
        assert!(f.app.cycle_done());
        seen.push(f.app.list().done());
    }
    assert_eq!(seen, [Recent, All, Hidden, Today]);
}

#[test]
fn c_reloads_only_to_show_all() {
    let mut f = fixture();
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    // Hiding completed tasks filters what is loaded.
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Today);
}

#[test]
fn only_a_view_change_reloads_completed_tasks() {
    let mut f = fixture();
    f.app.cycle_done();
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('3'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Char('3'))), None, "same view");
    assert_eq!(f.app.handle_key(key(KeyCode::Tab)), Some(Effect::Reload));

    // Recent work is always loaded.
    let mut f = fixture();
    assert_eq!(f.app.list().done(), CompletedFilter::Today);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('3'))), None);
    assert_eq!(f.app.handle_key(key(KeyCode::Tab)), None);
}

#[test]
fn completed_loads_a_page_at_a_time() {
    let mut f = fixture();
    // The server has many more older completed tasks than the one loaded.
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.press(KeyCode::Char('c'));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(f.app.older_not_loaded(), 239);
    assert!(render(&mut f.app, 60, 30).contains("Completed  1 · 239 more"));

    // The page depends on the view, so switching views reloads.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('3'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.older_not_loaded(), 249);
}

#[test]
fn a_reload_updates_how_many_older_tasks_are_still_on_the_server() {
    let mut f = Fixture::standard().with_done(CompletedFilter::All).build();
    let more = |app: &App| {
        app.rows().iter().find_map(|row| match row {
            Row::Section {
                key: SectionKey::Completed,
                more,
                ..
            } => Some(*more),
            _ => None,
        })
    };
    assert_eq!(more(&f.app), Some(0), "the one there is, loaded");
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    assert_eq!(more(&f.app), Some(239));
    assert!(render(&mut f.app, 60, 30).contains("Completed  1 · 239 more"));
}

#[test]
fn scrolling_search_results_loads_no_older_pages() {
    let mut f = fixture();
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "fin");
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    assert_eq!(
        f.app.data().older_limit(),
        100,
        "the search covers them all"
    );
}

#[test]
fn c_counts_older_tasks_that_are_not_loaded() {
    let mut f = fixture();
    let open: Vec<Task> = f
        .app
        .data()
        .tasks()
        .iter()
        .filter(|t| !t.is_completed())
        .cloned()
        .collect();
    set_tasks(&mut f.app, open);
    set_older(&mut f.app, older(3, &[(f.nudo, 3)]));
    // Nothing completed is loaded: today's and yesterday's need no reload.
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(f.app.older_not_loaded(), 3);
}

#[test]
fn reaching_the_end_loads_the_next_page() {
    let mut f = fixture();
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(f.app.data().older_limit(), 100);
    // The fixture's list is short: any move is within ten rows of the end.
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));
    assert_eq!(f.app.data().older_limit(), 200);

    // Everything loaded: moving is just moving.
    set_older(&mut f.app, older(250, &[(f.nudo, 1)]));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    assert_eq!(f.app.data().older_limit(), 200);
}

/// The count of the header of `key`.
fn header_count(app: &App, key: SectionKey) -> Option<usize> {
    sections(app)
        .into_iter()
        .find_map(|(k, count)| (k == key).then_some(count))
}

#[test]
fn headers_show_one_count_and_completed_today_has_its_own() {
    let mut f = fixture_with_recent_work();
    assert_eq!(header_count(&f.app, SectionKey::Today), Some(2));
    assert_eq!(header_count(&f.app, SectionKey::CompletedToday), Some(1));
    let screen = f.screen();
    assert!(screen.contains("Today  2"));
    assert!(screen.contains("Completed today  1"));
    assert!(!screen.contains(" / "));
}

#[test]
fn completed_today_goes_before_completed_yesterday_most_recent_first() {
    let mut f = fixture_with_recent_work();
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    let mut tasks = f.app.data().tasks().to_vec();
    let mut later = task("done later today", f.nudo, None, None);
    later.completed_at = Some(local_noon(TODAY) + chrono::Duration::hours(3));
    tasks.push(later);
    set_tasks(&mut f.app, tasks);
    let keys: Vec<SectionKey> = sections(&f.app).into_iter().map(|(k, _)| k).collect();
    let at = |key| keys.iter().position(|k| *k == key).expect("section");
    assert!(at(SectionKey::CompletedToday) > at(SectionKey::Today));
    assert!(at(SectionKey::CompletedToday) < at(SectionKey::Yesterday));
    let titles = titles(&f.app);
    let first = titles.iter().position(|t| t == "done later today").unwrap();
    let second = titles.iter().position(|t| t == "done here today").unwrap();
    assert_eq!(second, first + 1);

    // `c` down to today's work shows only that section.
    while f.app.list().done() != CompletedFilter::Today {
        f.app.cycle_done();
    }
    let keys: Vec<SectionKey> = sections(&f.app).into_iter().map(|(k, _)| k).collect();
    assert!(keys.contains(&SectionKey::CompletedToday));
    assert!(!keys.contains(&SectionKey::Yesterday));
}

/// Adds completed subtasks of `parent` from today, yesterday and long ago beside its open
/// one, and opens it with the focus on it.
fn open_with_done_subtasks(f: &mut Fixture, parent: TaskId) {
    let mut tasks = f.app.data().tasks().to_vec();
    for (title, day) in [
        ("sub today", TODAY),
        ("sub yesterday", "2026-10-18"),
        ("sub old", "2026-10-01"),
    ] {
        let mut sub = task(title, f.nudo, None, Some(parent));
        sub.completed_at = Some(local_noon(day));
        tasks.push(sub);
    }
    set_tasks(&mut f.app, tasks);
    f.resize(100, 40);
    select(&mut f.app, parent);
    f.press(KeyCode::Right);
    f.screen();
}

fn subtask_titles(f: &Fixture, parent: TaskId) -> Vec<String> {
    let subs = f.app.subtasks(parent);
    subs.iter().map(|t| t.title.clone()).collect()
}

const EVERY_SUBTASK: [&str; 4] = ["a subtask", "sub today", "sub yesterday", "sub old"];

#[test]
fn the_detail_lists_every_subtask_under_any_filter() {
    for done in [
        CompletedFilter::Today,
        CompletedFilter::Recent,
        CompletedFilter::All,
        CompletedFilter::Hidden,
    ] {
        let mut f = Fixture::standard().with_done(done).build();
        let parent = f.today;
        open_with_done_subtasks(&mut f, parent);
        assert_eq!(f.app.list().done(), done);
        assert_eq!(subtask_titles(&f, parent), EVERY_SUBTASK, "{done:?}");
        let screen = f.screen();
        assert!(screen.contains("3/4"), "{done:?}: {screen}");
        for title in EVERY_SUBTASK {
            assert!(screen.contains(title), "{done:?}, {title}: {screen}");
        }
    }
}

#[test]
fn c_beside_the_list_still_changes_the_list() {
    let mut f = fixture_with_recent_work();
    let parent = f.today;
    open_with_done_subtasks(&mut f, parent);
    f.resize(127, 40);
    f.screen();
    assert!(f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(subtask_titles(&f, parent), EVERY_SUBTASK);
}

#[test]
fn c_does_nothing_while_the_detail_is_alone() {
    let mut f = fixture();
    let parent = f.today;
    open_with_done_subtasks(&mut f, parent);
    f.resize(60, 40);
    f.screen();
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(!f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::DEFAULT);
    assert_eq!(subtask_titles(&f, parent), EVERY_SUBTASK);
}

#[test]
fn c_with_an_open_task_beside_and_nothing_completed_still_moves_on() {
    let mut f = fixture();
    let open: Vec<Task> = f
        .app
        .data()
        .tasks()
        .iter()
        .filter(|t| !t.is_completed())
        .cloned()
        .collect();
    set_tasks(&mut f.app, open);
    f.resize(127, 40);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.screen();
    assert!(f.app.detail_open());
    assert!(f.app.frame_map().beside);
    assert!(f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
}

#[test]
fn the_arrows_reach_old_completed_subtasks() {
    let mut f = Fixture::standard()
        .with_done(CompletedFilter::Hidden)
        .build();
    let parent = f.today;
    open_with_done_subtasks(&mut f, parent);
    let mut reached = Vec::new();
    for _ in 0..4 {
        f.press(KeyCode::Down);
        reached.push(f.app.detail_subtask().map(|t| t.title.clone()));
    }
    let expected = EVERY_SUBTASK.map(|t| Some(t.to_string()));
    assert_eq!(reached, expected);
}

/// Where the header drew `button` in the last frame.
fn header_button(app: &App, button: crate::tui::app::frame_map::HeaderButton) -> (u16, u16) {
    let (area, _) = app
        .frame_map()
        .header
        .iter()
        .find(|(_, b)| *b == button)
        .unwrap_or_else(|| panic!("no {button:?}"));
    (area.x, area.y)
}

#[test]
fn the_header_shows_the_completed_filter_unless_it_hides_them() {
    use crate::tui::app::frame_map::HeaderButton;

    let mut f = fixture();
    let screen = render(&mut f.app, 100, 20);
    let header = screen.lines().next().unwrap();
    assert!(header.contains("done: today ✕"), "{screen}");
    // A click on it moves it on, as `c` does.
    let cycle = header_button(&f.app, HeaderButton::CycleDone);
    assert_eq!(click(&mut f.app, cycle), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("done: today/yesterday ✕"), "{screen}");
    // Its `✕` hides them, and the filter leaves the header.
    let reset = header_button(&f.app, HeaderButton::ResetDone);
    assert_eq!(click(&mut f.app, reset), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    let screen = render(&mut f.app, 100, 20);
    assert!(!screen.contains("done:"), "{screen}");
    assert!(
        !f.app.frame_map().header.iter().any(|(area, b)| area.y == 0
            && matches!(b, HeaderButton::CycleDone | HeaderButton::ResetDone)),
        "only the list's own button is left"
    );
    // The list's button brings them back.
    let cycle = header_button(&f.app, HeaderButton::CycleDone);
    assert_eq!(click(&mut f.app, cycle), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Today);
}

/// On a narrow terminal, a task left open behind the list (`←` from it) leaves the list on
/// screen: `c` and the button change its completed tasks; over the lone detail they do not.
#[test]
fn c_changes_the_list_alone_on_screen_with_a_task_open_behind_it() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    render(&mut f.app, 60, 24);
    assert!(!f.app.frame_map().beside, "no room beside");
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    render(&mut f.app, 60, 24);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(
        f.app.list().done(),
        CompletedFilter::Today,
        "the detail is alone"
    );

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.detail_open(), "still open, behind the list");
    render(&mut f.app, 60, 24);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    // The button does the same.
    render(&mut f.app, 60, 24);
    let (area, _) = *(f.app.frame_map().header.iter())
        .find(|(_, b)| *b == HeaderButton::CycleDone)
        .expect("the button is drawn");
    assert_eq!(click(&mut f.app, (area.x, area.y)), Some(Effect::Reload));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
}

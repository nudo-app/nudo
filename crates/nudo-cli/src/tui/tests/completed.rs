use super::*;

#[test]
fn completed_tasks_show_on_request() {
    let mut f = fixture();
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Completed)
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Completed, 1)));
}

#[test]
fn recent_work_shows_by_default() {
    let mut f = fixture_with_recent_work();
    // The starting project: today's at the end of Today, yesterday's last.
    assert_eq!(
        titles(&f.app)[1..4],
        ["due today", "  a subtask", "done here today"]
    );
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
    use SectionKey::{Completed, Today, Yesterday};

    let mut f = fixture_with_recent_work();
    let done_sections = |app: &App| {
        let mut keys: Vec<SectionKey> = sections(app)
            .into_iter()
            .map(|(k, _)| k)
            .filter(|k| matches!(k, SectionKey::Yesterday | SectionKey::Completed))
            .collect();
        if titles(app).iter().any(|t| t == "done here today") {
            keys.insert(0, SectionKey::Today);
        }
        keys
    };
    assert_eq!(done_sections(&f.app), [Today, Yesterday]);
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(done_sections(&f.app), [Today, Yesterday, Completed]);
    assert!(render(&mut f.app, 60, 30).contains("done: all"));
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert_eq!(done_sections(&f.app), []);
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Today);
    assert_eq!(done_sections(&f.app), [Today]);
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(done_sections(&f.app), [Today, Yesterday]);
}

#[test]
fn c_skips_steps_that_change_nothing() {
    // Nothing done today or yesterday: only "all" and "none" differ.
    let mut f = fixture();
    assert!(f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert!(f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert!(f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::All);

    // No completed task at all: c does nothing.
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
    assert!(!f.app.cycle_done());
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
}

#[test]
fn c_reloads_only_to_show_all() {
    let mut f = fixture();
    f.app.cycle_done();
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    // Hiding completed tasks filters what is loaded.
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
}

#[test]
fn only_a_view_change_reloads_completed_tasks() {
    let mut f = fixture();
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
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('3'))), None);
    assert_eq!(f.app.handle_key(key(KeyCode::Tab)), None);
}

#[test]
fn completed_loads_a_page_at_a_time() {
    let mut f = fixture();
    // The server has many more older completed tasks than the one loaded.
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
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
    assert_eq!(f.app.handle_key(key(KeyCode::Char('c'))), None);
    assert_eq!(
        f.app.list().done(),
        CompletedFilter::Recent,
        "nothing completed at all"
    );

    set_older(&mut f.app, older(3, &[(f.nudo, 3)]));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
}

#[test]
fn reaching_the_end_loads_the_next_page() {
    let mut f = fixture();
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.data().older_limit(), 100);
    // The fixture's list is short: any move is within ten rows of the end.
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));
    assert_eq!(f.app.data().older_limit(), 200);

    // Everything loaded: moving is just moving.
    set_older(&mut f.app, older(250, &[(f.nudo, 1)]));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    assert_eq!(f.app.data().older_limit(), 200);
}

/// The `(count, done)` of the Today header.
fn today_header(app: &App) -> Option<(usize, usize)> {
    app.rows().iter().find_map(|row| match *row {
        Row::Section {
            key: SectionKey::Today,
            count,
            done,
            ..
        } => Some((count, done)),
        _ => None,
    })
}

#[test]
fn the_today_header_shows_how_many_of_its_tasks_are_done() {
    let mut f = fixture_with_recent_work();
    assert_eq!(today_header(&f.app), Some((3, 1)));
    assert!(f.screen().contains("Today  1 / 3"));
}

#[test]
fn the_today_header_shows_one_count_when_none_of_its_tasks_is_done() {
    let mut f = fixture();
    assert_eq!(today_header(&f.app), Some((2, 0)));
    let screen = f.screen();
    assert!(screen.contains("Today  2"));
    assert!(!screen.contains("Today  2 /"));
}

#[test]
fn the_today_header_shows_one_count_when_completed_tasks_are_hidden() {
    let mut f = with_recent_work(
        Fixture::standard()
            .with_done(CompletedFilter::Hidden)
            .build(),
    );
    assert_eq!(today_header(&f.app), Some((2, 0)));
    let screen = f.screen();
    assert!(screen.contains("Today  2"));
    assert!(!screen.contains(" / "));
}

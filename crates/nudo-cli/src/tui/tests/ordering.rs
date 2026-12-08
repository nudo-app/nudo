use nudo_core::model::ProjectSummary;

use super::*;

fn app_with(tasks: Vec<Task>, nudo: ProjectSummary) -> App {
    let mut app = App::new(Some(nudo.project.id), day(TODAY), "host:7878".into());
    load(&mut app, vec![nudo], tasks);
    app
}

#[test]
fn overdue_goes_oldest_first() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let tasks = vec![
        task("30 Sep", id, Some("2026-09-30"), None),
        task("30 Jul", id, Some("2026-07-30"), None),
        task("31 Jul", id, Some("2026-07-31"), None),
        task("29 Oct", id, Some("2026-10-29"), None),
    ];
    // Oct 29 is in the future relative to TODAY, so use a later day.
    let mut app = App::new(Some(id), day("2026-11-05"), "host:7878".into());
    load(&mut app, vec![p], tasks);
    assert_eq!(titles(&app), ["30 Jul", "31 Jul", "30 Sep", "29 Oct"]);
    assert!(sections(&app).is_empty(), "a lone section has no header");
}

#[test]
fn upcoming_goes_soonest_first() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let tasks = vec![
        task("b", id, Some("2026-10-25"), None),
        task("c", id, Some("2026-11-02"), None),
        task("a", id, Some("2026-10-21"), None),
    ];
    let app = app_with(tasks, p);
    assert_eq!(titles(&app), ["a", "b", "c"]);
    assert!(sections(&app).is_empty(), "a lone section has no header");
}

#[test]
fn same_date_keeps_the_server_order() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let tasks = vec![
        task("late 1", id, Some("2026-10-10"), None),
        task("late 2", id, Some("2026-10-10"), None),
        task("early", id, Some("2026-10-01"), None),
        task("far", id, Some("2026-10-30"), None),
        task("soon 1", id, Some("2026-10-22"), None),
        task("soon 2", id, Some("2026-10-22"), None),
    ];
    let app = app_with(tasks, p);
    assert_eq!(
        titles(&app),
        ["early", "late 1", "late 2", "soon 1", "soon 2", "far"]
    );
}

#[test]
fn no_date_goes_newest_first() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let tasks = vec![
        task("oldest", id, None, None),
        task("middle", id, None, None),
        task("newest", id, None, None),
    ];
    let app = app_with(tasks, p);
    assert_eq!(titles(&app), ["newest", "middle", "oldest"]);
    assert!(sections(&app).is_empty(), "a lone section has no header");
}

#[test]
fn subtasks_of_a_no_date_task_stay_in_their_order() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let parent = task("parent", id, None, None);
    let first = task("first", id, None, Some(parent.id));
    let second = task("second", id, None, Some(parent.id));
    let app = app_with(vec![parent, first, second], p);
    assert_eq!(titles(&app), ["parent", "  first", "  second"]);
}

#[test]
fn upcoming_view_lists_days_soonest_first() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let tasks = vec![
        task("d21", id, Some("2026-10-21"), None),
        task("d30", id, Some("2026-10-30"), None),
        task("d25", id, Some("2026-10-25"), None),
        task("old", id, Some("2026-10-01"), None),
    ];
    let mut app = app_with(tasks, p);
    app.handle_key(key(KeyCode::Char('2')));
    assert_eq!(app.list().view(), View::Upcoming);
    assert_eq!(
        sections(&app),
        [
            (SectionKey::Date(day("2026-10-21")), 1),
            (SectionKey::Date(day("2026-10-25")), 1),
            (SectionKey::Date(day("2026-10-30")), 1),
        ]
    );
    assert_eq!(titles(&app), ["d21", "d25", "d30"]);
}

#[test]
fn other_sections_keep_their_place() {
    let mut f = fixture_with_recent_work();
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    let keys: Vec<_> = sections(&f.app).into_iter().map(|(k, _)| k).collect();
    assert_eq!(
        keys,
        [
            SectionKey::Overdue,
            SectionKey::Today,
            SectionKey::Upcoming,
            SectionKey::NoDate,
            SectionKey::CompletedToday,
            SectionKey::Yesterday,
            SectionKey::Completed,
        ]
    );
}

#[test]
fn subtasks_keep_their_order_under_the_parent() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let parent = task("parent", id, Some("2026-10-10"), None);
    let first = task("first", id, Some("2026-10-18"), Some(parent.id));
    let second = task("second", id, Some("2026-10-01"), Some(parent.id));
    let other = task("other", id, Some("2026-10-05"), None);
    let app = app_with(vec![parent, first, second, other], p);
    assert_eq!(titles(&app), ["other", "parent", "  first", "  second"]);
}

#[test]
fn completed_tasks_stay_after_the_open_ones() {
    let p = project("nudo", ProjectKind::Git);
    let id = p.project.id;
    let mut done = task("done", id, Some("2026-10-01"), None);
    done.completed_at = Some(local_noon(TODAY));
    let open = task("open", id, Some(TODAY), None);
    let late = task("late", id, Some("2026-10-02"), None);
    let app = app_with(vec![done, open, late], p);
    assert_eq!(titles(&app), ["late", "open", "done"]);
}

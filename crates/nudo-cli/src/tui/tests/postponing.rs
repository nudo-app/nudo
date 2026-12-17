use super::*;

fn set_due(app: &mut App, id: TaskId, due: Option<&str>) {
    let mut tasks = app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == id).unwrap().due_date = due.map(day);
    set_tasks(app, tasks);
}

fn press(f: &mut Fixture, c: char) -> Option<Effect> {
    f.app.handle_key(key(KeyCode::Char(c)))
}

fn someday(f: &Fixture) -> TaskId {
    f.app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "someday")
        .unwrap()
        .id
}

#[test]
fn t_sets_the_due_date_to_today() {
    let mut f = fixture();
    for id in [f.later, f.late, someday(&f)] {
        select(&mut f.app, id);
        assert_eq!(
            press(&mut f, 't'),
            Some(Effect::set_due(&f.app, id, Some(day(TODAY))))
        );
    }
    // Already due today: nothing to change.
    select(&mut f.app, f.today);
    assert_eq!(press(&mut f, 't'), None);
}

#[test]
fn plus_postpones_from_the_later_of_the_due_date_and_today() {
    let mut f = fixture();
    for (id, expected) in [
        (f.later, "2026-10-25"),
        (f.late, "2026-10-20"),
        (someday(&f), "2026-10-20"),
        (f.today, "2026-10-20"),
    ] {
        select(&mut f.app, id);
        assert_eq!(
            press(&mut f, '+'),
            Some(Effect::set_due(&f.app, id, Some(day(expected))))
        );
    }
}

#[test]
fn minus_brings_forward_one_day() {
    let mut f = fixture();
    for (id, expected) in [
        (f.later, "2026-10-23"),
        (f.today, "2026-10-18"),
        (f.late, "2026-10-14"),
    ] {
        select(&mut f.app, id);
        assert_eq!(
            press(&mut f, '-'),
            Some(Effect::set_due(&f.app, id, Some(day(expected))))
        );
    }
    // Without a due date there is nothing to bring forward.
    let someday = someday(&f);
    select(&mut f.app, someday);
    assert_eq!(press(&mut f, '-'), None);
}

#[test]
fn both_keys_act_on_the_highlighted_subtask() {
    let mut f = fixture();
    let child = f.child;
    set_due(&mut f.app, child, Some("2026-10-25"));
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(
        press(&mut f, 't'),
        Some(Effect::set_due(&f.app, f.child, Some(day(TODAY))))
    );
    assert_eq!(
        press(&mut f, '+'),
        Some(Effect::set_due(&f.app, f.child, Some(day("2026-10-26"))))
    );
    assert_eq!(
        press(&mut f, '-'),
        Some(Effect::set_due(&f.app, f.child, Some(day("2026-10-24"))))
    );
}

#[test]
fn both_keys_do_nothing_on_a_section_header() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Home));
    assert!(matches!(f.app.rows()[0], Row::Section { .. }));
    assert_eq!(press(&mut f, 't'), None);
    assert_eq!(press(&mut f, '+'), None);
    assert_eq!(press(&mut f, '-'), None);
}

#[test]
fn the_selection_moves_on_when_the_task_leaves_the_view() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(f.app.list().view(), View::Today);
    // The only overdue task goes to tomorrow: its section goes with it, and the
    // selection lands on the next task.
    select(&mut f.app, f.late);
    set_due(&mut f.app, f.late, Some("2026-10-20"));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

#[test]
fn the_selection_never_rests_on_a_header() {
    let mut f = fixture();
    // The last task of the Upcoming section leaves; the header of the next section
    // takes its place in the list, and the selection moves past it.
    let mut tasks = f.app.data().tasks().to_vec();
    let mut second = task("next month", f.nudo, Some("2026-11-20"), None);
    second.position = 2.0;
    let second_id = second.id;
    tasks.push(second);
    set_tasks(&mut f.app, tasks.clone());
    select(&mut f.app, second_id);
    tasks.retain(|t| t.id != second_id);
    set_tasks(&mut f.app, tasks);
    assert!(f.app.selected_task().is_some());
    assert!(!matches!(
        f.app.rows()[f.app.list().selected()],
        Row::Section { .. }
    ));
}

#[test]
fn the_keys_are_in_the_help() {
    for (key, what) in [
        ("t", "Due today"),
        ("+", "Postpone"),
        ("-", "Bring forward"),
    ] {
        assert!(
            crate::tui::shared::keymap::help_rows().any(|(k, w)| k == key && w.contains(what)),
            "{key}"
        );
    }
}

#[test]
fn the_due_prompt_takes_past_days() {
    let client = crate::client::tests::nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    for (title, typed, due) in [
        ("offset", "-1", "2026-10-18"),
        ("word", "ayer", "2026-10-18"),
        ("older", "anteayer", "2026-10-17"),
        ("weeks", "-1w", "2026-10-12"),
    ] {
        app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut app, title);
        let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
        crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
        app.handle_key(key(KeyCode::Esc));
        let id = app.selected_task().unwrap().id;

        app.handle_key(key(KeyCode::Char('d')));
        app.handle_key(ctrl('u'));
        type_text(&mut app, typed);
        let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
        assert_eq!(
            effect,
            Effect::set_due_at(&app, id, Some(day(due)), None),
            "{typed}"
        );
        crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));

        let task = app.data().tasks().iter().find(|t| t.id == id).unwrap();
        assert_eq!(task.due_date, Some(day(due)), "{typed}");
        select(&mut app, id);
        assert_eq!(selected_section(&app), Some(SectionKey::Overdue), "{typed}");
    }
}

#[test]
fn a_time_survives_postponing_and_is_restored_by_undo() {
    let client = crate::client::tests::nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut app, "timed");
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    app.handle_key(key(KeyCode::Esc));
    let id = app.selected_task().unwrap().id;
    // The All view keeps the task in sight whatever its date.
    app.handle_key(key(KeyCode::Char('4')));
    select(&mut app, id);
    let due = |app: &App| {
        let task = app.data().tasks().iter().find(|t| t.id == id).unwrap();
        (task.due_date, task.due_time)
    };
    let ten = NaiveTime::from_hms_opt(10, 0, 0);

    // The date field writes the date and the time.
    app.handle_key(key(KeyCode::Char('d')));
    app.handle_key(ctrl('u'));
    type_text(&mut app, "2026-10-25 10:00");
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day("2026-10-25")), ten));

    // Postponing and "today" only send a date: the time stays.
    select(&mut app, id);
    let effect = app.handle_key(key(KeyCode::Char('+'))).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day("2026-10-26")), ten));
    select(&mut app, id);
    let effect = app.handle_key(key(KeyCode::Char('t'))).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day(TODAY)), ten));

    // Bringing forward keeps it too, and undo restores the day.
    select(&mut app, id);
    let effect = app.handle_key(key(KeyCode::Char('-'))).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day("2026-10-18")), ten));
    let effect = app.handle_key(key(KeyCode::Char('u'))).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day(TODAY)), ten));

    // A day alone removes it, and undo brings both back.
    select(&mut app, id);
    app.handle_key(key(KeyCode::Char('d')));
    app.handle_key(ctrl('u'));
    type_text(&mut app, "2026-10-27");
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day("2026-10-27")), None));
    let effect = app.handle_key(key(KeyCode::Char('u'))).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(due(&app), (Some(day(TODAY)), ten));
}

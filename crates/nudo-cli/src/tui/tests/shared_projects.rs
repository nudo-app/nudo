//! A project that is shared is marked in the sidebar, with an icon or, without icons, a
//! plain mark; one that is not has none.

use super::*;

/// The fixture with a `team` project that is shared and a `solo` one that is not.
fn with_shared(icons: bool) -> Fixture {
    let mut team = fixture::project("team", ProjectKind::Dir);
    team.project.shared = true;
    let solo = fixture::project("solo", ProjectKind::Dir);
    let f = Fixture::standard().with_projects(vec![team, solo]);
    if icons { f.with_icons() } else { f }.build()
}

/// The sidebar line of the project called `name`.
fn line_of(screen: &str, name: &str) -> String {
    screen
        .lines()
        .find(|line| line.contains(name))
        .unwrap_or_else(|| panic!("no line for {name}: {screen}"))
        .to_string()
}

#[test]
fn a_shared_project_has_a_mark_in_the_sidebar_even_without_icons() {
    let mut f = with_shared(false);
    let screen = f.screen();
    assert!(line_of(&screen, "team").contains("⇄ team"), "{screen}");
    assert!(!line_of(&screen, "solo").contains('⇄'), "{screen}");
}

#[test]
fn a_shared_project_has_the_icon_of_people_with_icons() {
    let mut f = with_shared(true);
    let screen = f.screen();
    assert!(line_of(&screen, "team").contains('\u{f0c0}'), "{screen}");
    assert!(!line_of(&screen, "solo").contains('\u{f0c0}'), "{screen}");
}

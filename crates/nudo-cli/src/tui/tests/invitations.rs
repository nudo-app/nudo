//! The invitations to projects: their notice in the header, their popup, and answering one
//! against a server with two users.

use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

use chrono::DateTime;
use nudo_core::Store;
use nudo_core::api::{AddMember, ProjectInvitation, ResolveRequest};
use nudo_core::model::{ProjectKind, Role};
use nudo_core::project::ProjectIdentity;

use super::*;
use crate::client::Client;
use crate::tui::runtime::load::Loaded;
use crate::tui::shared::effect::Answer;
use crate::tui::{apply, load};

fn invitation(name: &str, keys: &[&str]) -> ProjectInvitation {
    ProjectInvitation {
        project_id: ProjectId::now_v7(),
        name: name.into(),
        keys: keys.iter().map(ToString::to_string).collect(),
        role: Role::Editor,
        invited_by: "marta".into(),
        invited_at: DateTime::UNIX_EPOCH,
    }
}

/// The fixture with these pending invitations.
fn invited(invitations: Vec<ProjectInvitation>) -> Fixture {
    let mut f = Fixture::standard().build();
    f.app.set_invitations(invitations);
    f
}

/// The first line of the screen, where the notice is.
fn header(f: &mut Fixture) -> String {
    f.screen().lines().next().unwrap_or_default().to_string()
}

fn garden() -> ProjectInvitation {
    invitation(
        "garden",
        &["git:forge.example.com/marta/garden", "dir:garden"],
    )
}

#[test]
fn the_header_counts_the_pending_invitations_and_says_nothing_without_any() {
    assert!(!header(&mut invited(Vec::new())).contains('✉'));
    let mut f = invited(vec![garden(), invitation("bikes", &["dir:bikes"])]);
    assert!(header(&mut f).contains("✉ 2"), "{}", header(&mut f));
    let mut icons = Fixture::standard().with_icons().build();
    icons.app.set_invitations(vec![garden()]);
    assert!(header(&mut icons).contains("\u{f0e0} 1"));
}

#[test]
fn a_header_with_no_room_leaves_the_notice_out_and_i_still_opens_the_popup() {
    let mut f = invited(vec![garden()]);
    f.resize(12, 20);
    assert!(!header(&mut f).contains('✉'));
    f.press(KeyCode::Char('I'));
    assert!(matches!(f.app.modal(), Modal::Invitations(_)));
}

#[test]
fn i_and_a_click_on_the_notice_open_the_popup_from_any_panel() {
    for focus in [Focus::List, Focus::Sidebar, Focus::Detail] {
        let mut f = invited(vec![garden()]);
        f.focus(focus);
        f.press(KeyCode::Char('I'));
        assert!(matches!(f.app.modal(), Modal::Invitations(_)), "{focus:?}");
        f.press(KeyCode::Esc);
        assert_eq!(f.app.modal(), &Modal::None);
    }
    let mut f = invited(vec![garden()]);
    let at = spot(&f.screen(), "✉ 1");
    assert_eq!(click(&mut f.app, at), None);
    let screen = f.screen();
    for text in [
        "Invitations",
        "garden  from marta",
        "Your repos with these keys will use the project:",
        "git:forge.example.com/marta/garden",
        "dir:garden",
    ] {
        assert!(screen.contains(text), "{text} in:\n{screen}");
    }
}

#[test]
fn without_invitations_i_opens_nothing() {
    let mut f = invited(Vec::new());
    assert_eq!(f.press(KeyCode::Char('I')), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn answering_closes_the_popup_and_accepts_the_keys_it_showed() {
    let shown = garden();
    let answer = |accept| {
        Effect::AnswerInvitation(Answer {
            accept,
            project: shown.project_id,
            name: shown.name.clone(),
            keys: shown.keys.clone(),
        })
    };
    let (accepted, declined) = (answer(true), answer(false));
    for (key, effect) in [('a', &accepted), ('d', &declined)] {
        let mut f = invited(vec![shown.clone()]);
        f.press(KeyCode::Char('I'));
        assert!(f.app.key_may_write(KeyEvent::from(KeyCode::Char(key))));
        assert_eq!(f.press(KeyCode::Char(key)).as_ref(), Some(effect));
        assert_eq!(f.app.modal(), &Modal::None);
    }
    for (label, effect) in [("a accept", accepted), ("d decline", declined)] {
        let mut f = invited(vec![shown.clone()]);
        f.press(KeyCode::Char('I'));
        let at = spot(&f.screen(), label);
        let down = mouse(MouseEventKind::Down(MouseButton::Left), at);
        assert!(f.app.mouse_may_write(down), "{label}");
        assert_eq!(click(&mut f.app, at), Some(effect));
        assert_eq!(f.app.modal(), &Modal::None);
    }
}

#[test]
fn a_click_selects_an_invitation_and_the_wheel_moves_as_the_arrows_do() {
    let mut f = invited(vec![garden(), invitation("bikes", &["dir:bikes"])]);
    f.press(KeyCode::Char('I'));
    let at = spot(&f.screen(), "bikes  from");
    assert!(
        !f.app
            .mouse_may_write(mouse(MouseEventKind::Down(MouseButton::Left), at))
    );
    assert_eq!(click(&mut f.app, at), None);
    let screen = f.screen();
    assert!(screen.contains("▌ bikes"), "{screen}");
    assert!(screen.contains("dir:bikes"), "{screen}");
    let up = mouse(MouseEventKind::ScrollUp, at);
    assert_eq!(f.app.handle_mouse(up, Instant::now()), None);
    assert!(f.screen().contains("▌ garden"));
}

#[test]
fn a_reload_updates_the_open_popup_and_closes_it_once_none_is_left() {
    let (first, second) = (garden(), invitation("bikes", &["dir:bikes"]));
    let mut f = invited(vec![first.clone(), second.clone()]);
    f.press(KeyCode::Char('I'));
    f.screen();
    // The selected one is withdrawn: the selection moves to the next one.
    f.app.set_invitations(vec![second]);
    let screen = f.screen();
    assert!(screen.contains("▌ bikes"), "{screen}");
    assert!(!screen.contains("garden  from"), "{screen}");
    f.app.set_invitations(Vec::new());
    assert_eq!(f.app.modal(), &Modal::None);
    assert!(!header(&mut f).contains('✉'));
}

#[test]
fn a_reload_that_could_not_ask_keeps_the_invitations_it_had() {
    let mut f = invited(vec![garden()]);
    Loaded::of(Vec::new(), Vec::new()).apply(&mut f.app);
    assert_eq!(f.app.invitations().len(), 1);
    Loaded::of(Vec::new(), Vec::new())
        .with_invitations(Vec::new())
        .apply(&mut f.app);
    assert_eq!(f.app.invitations(), []);
}

/// A server where the admin shares the project `garden` and `ana` has been invited to it.
struct Shared {
    admin: Client,
    ana: Client,
    project: ProjectId,
    ana_id: Uuid,
}

fn repo(client: &Client, key: &str) -> ProjectId {
    let request = ResolveRequest {
        identity: ProjectIdentity {
            key: key.into(),
            aliases: Vec::new(),
            name: "garden".into(),
            kind: ProjectKind::Git,
            root: PathBuf::from("/tmp/garden"),
        },
        machine: "laptop".into(),
        create: true,
    };
    client.resolve(&request).unwrap().id
}

impl Shared {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                let store = Store::open_in_memory().unwrap();
                let state = nudod::AppState::new(store, Some("admin-token".into()));
                axum::serve(listener, nudod::router(state)).await.unwrap();
            });
        });
        let client = |token: Option<String>| {
            Client::with_timeout(server.clone(), token, Duration::from_secs(5))
        };
        let admin = client(Some("Bearer admin-token".into()));
        let code = admin.invite_user("ana").unwrap().code;
        let token = client(None).pair(&code, None).unwrap().token;
        let ana = client(Some(format!("Bearer {token}")));
        let project = repo(&admin, "forge.example.com/marta/garden");
        let users = admin.users().unwrap();
        let ana_id = users.iter().find(|user| user.name == "ana").unwrap().id;
        Self {
            admin,
            ana,
            project,
            ana_id,
        }
    }

    fn invite(&self) {
        let request = AddMember {
            user_id: self.ana_id,
            role: Role::Editor,
        };
        self.admin
            .add_project_member(self.project, &request)
            .unwrap();
    }

    /// The TUI of `ana`, loaded, with the popup of the invitations open.
    fn popup(&self) -> App {
        let mut app = App::new(None, day(TODAY), "test".into());
        load(&self.ana, &mut app).unwrap();
        app.handle_key(key(KeyCode::Char('I')));
        assert!(matches!(app.modal(), Modal::Invitations(_)));
        app
    }

    /// Presses `c` in the popup and carries out what it asks for.
    fn answer(&self, app: &mut App, c: char) {
        let effect = app.handle_key(key(KeyCode::Char(c))).expect("an effect");
        apply(&self.ana, app, effect, |_, _| panic!("no editor"));
    }

    fn footer(app: &mut App) -> String {
        render(app, 100, 30)
    }

    fn is_member(&self) -> bool {
        let members = self.admin.project_members(self.project).unwrap();
        members
            .iter()
            .any(|m| m.user_id == self.ana_id && !m.pending)
    }
}

#[test]
fn accepting_joins_the_project_and_the_reload_brings_it() {
    let shared = Shared::new();
    shared.invite();
    let mut app = shared.popup();
    shared.answer(&mut app, 'a');
    assert!(shared.is_member());
    assert_eq!(app.invitations(), []);
    assert!(
        app.data()
            .projects()
            .iter()
            .any(|p| p.project.id == shared.project)
    );
    let screen = Shared::footer(&mut app);
    assert!(screen.contains("You joined garden"), "{screen}");
}

#[test]
fn declining_takes_the_invitation_away() {
    let shared = Shared::new();
    shared.invite();
    let mut app = shared.popup();
    shared.answer(&mut app, 'd');
    assert!(!shared.is_member());
    assert_eq!(app.invitations(), []);
    let screen = Shared::footer(&mut app);
    assert!(
        screen.contains("Declined the invitation to garden"),
        "{screen}"
    );
}

#[test]
fn a_key_of_another_project_is_explained_and_the_invitation_stays() {
    let shared = Shared::new();
    repo(&shared.ana, "forge.example.com/marta/garden");
    shared.invite();
    let mut app = shared.popup();
    shared.answer(&mut app, 'a');
    assert!(!shared.is_member());
    assert_eq!(app.invitations().len(), 1);
    let screen = Shared::footer(&mut app);
    let why = "You already have a project with one of these keys";
    assert!(screen.contains(why), "{screen}");
}

#[test]
fn answering_an_invitation_taken_back_says_so_and_reloads() {
    for c in ['a', 'd'] {
        let shared = Shared::new();
        shared.invite();
        let mut app = shared.popup();
        shared
            .admin
            .remove_project_member(shared.project, shared.ana_id)
            .unwrap();
        shared.answer(&mut app, c);
        assert_eq!(app.invitations(), [], "{c}");
        let screen = Shared::footer(&mut app);
        let why = "The invitation to garden no longer exists";
        assert!(screen.contains(why), "{c}: {screen}");
    }
}

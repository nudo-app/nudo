//! The app the TUI tests start from, and the ways to change it that real use takes. Data
//! goes in as the worker's load result does ([`Loaded::apply`]), the settings and the
//! terminal through the setters `tui::run` and the event loop call, the connection through
//! the stand-ins of `app/testing.rs`, and everything else through keys. [`App`]'s fields are
//! private.

use chrono::{NaiveDate, Utc};
use nudo_core::model::{
    Comment, CommentId, Label, LabelId, LinkId, LinkKind, LinkState, Project, ProjectId,
    ProjectKind, ProjectSummary, Rgb, Task, TaskCount, TaskId,
};
use ratatui::crossterm::event::KeyCode;

use super::{Drive, TODAY, day, key, render, titles};
use crate::tui::app::{App, CompletedFilter, Focus, Live, Modal, Row, SectionKey, View};
use crate::tui::runtime::load::Loaded;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap;
use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use crate::tui::shared::links::OpenUrl;
use crate::tui::shared::msg::Msg;
use crate::tui::shared::theme::Theme;
use crate::tui::update::update;

/// The terminal's size when a test does not say: room for the sidebar.
const SIZE: (u16, u16) = (100, 30);

pub(in crate::tui) fn project(name: &str, kind: ProjectKind) -> ProjectSummary {
    ProjectSummary {
        project: Project {
            id: ProjectId::now_v7(),
            key: name.into(),
            name: name.into(),
            kind,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
            stages: Vec::new(),
            role: nudo_core::model::Role::Owner,
            shared: false,
        },
        open_tasks: 0,
        overdue_tasks: 0,
    }
}

pub(in crate::tui) fn task(
    title: &str,
    project: ProjectId,
    due: Option<&str>,
    parent: Option<TaskId>,
) -> Task {
    Task {
        stage: None,
        completed_from: None,
        stage_entered_at: None,
        created_by: None,
        completed_by: None,
        id: TaskId::now_v7(),
        project_id: project,
        parent_id: parent,
        title: title.into(),
        notes_md: String::new(),
        due_date: due.map(day),
        due_time: None,
        completed_at: None,
        position: 1.0,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        deleted_at: None,
        labels: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
        depends_on: Vec::new(),
        blocks: Vec::new(),
    }
}

/// A label of `project` named `name`, of color `rrggbb`.
pub(in crate::tui) fn label(name: &str, color: &str, project: ProjectId) -> Label {
    Label {
        id: LabelId::now_v7(),
        project_id: project,
        name: name.into(),
        color: color.parse::<Rgb>().unwrap(),
        description: String::new(),
    }
}

/// A comment on `task`, made at `at`.
pub(in crate::tui) fn comment(task: TaskId, body: &str, at: chrono::DateTime<Utc>) -> Comment {
    Comment {
        id: CommentId::now_v7(),
        task_id: task,
        body_md: body.into(),
        author: String::new(),
        created_at: at,
        ..Comment::default()
    }
}

/// A live link to an issue at `url`, with the remote's `title` and `state`.
pub(in crate::tui) fn remote_link(
    url: &str,
    title: &str,
    state: LinkState,
) -> nudo_core::model::TaskLink {
    nudo_core::model::TaskLink {
        id: LinkId::now_v7(),
        source: "github:github.com/xleon/nudo".into(),
        kind: LinkKind::Issue,
        remote_id: "1".into(),
        url: url.into(),
        title: title.into(),
        state,
        name: String::new(),
    }
}

/// The address `dest`, which must be one a link can open.
pub(in crate::tui) fn open_url(dest: &str) -> OpenUrl {
    OpenUrl::parse(dest).unwrap_or_else(|| panic!("{dest:?} is no address to open"))
}

/// Noon of a day, in the local time zone.
pub(in crate::tui) fn local_noon(date: &str) -> chrono::DateTime<Utc> {
    day(date)
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .to_utc()
}

/// An app with a project `nudo` (the home one), another project and the inbox.
pub(super) struct Fixture {
    pub(super) app: App,
    pub(super) nudo: ProjectId,
    pub(super) other: ProjectId,
    pub(super) late: TaskId,
    pub(super) today: TaskId,
    pub(super) child: TaskId,
    pub(super) later: TaskId,
    /// The terminal's size, which [`Fixture::screen`] draws at.
    size: (u16, u16),
}

/// The standard fixture, built.
pub(super) fn fixture() -> Fixture {
    Fixture::standard().build()
}

/// The fixture plus work done today and yesterday.
pub(super) fn fixture_with_recent_work() -> Fixture {
    with_recent_work(fixture())
}

/// `f` plus work done today and yesterday, in both projects.
pub(super) fn with_recent_work(mut f: Fixture) -> Fixture {
    let mut tasks = f.app.data().tasks().to_vec();
    let mut today = task("done here today", f.nudo, None, None);
    today.completed_at = Some(local_noon(TODAY));
    let mut here = task("done here yesterday", f.nudo, None, None);
    here.completed_at = Some(local_noon("2026-10-18"));
    let mut there = task("done there yesterday", f.other, Some("2026-10-30"), None);
    there.completed_at = Some(local_noon("2026-10-18"));
    tasks.extend([today, here, there]);
    set_tasks(&mut f.app, tasks);
    f
}

/// How a [`Fixture`] starts. [`Builder::build`] applies it in the order a session goes:
/// the settings `tui::run` reads, the terminal's size and the connection the event loop
/// sees, the first load, and then the keys.
pub(super) struct Builder {
    projects: Vec<ProjectSummary>,
    tasks: Vec<Task>,
    /// `nudo` and `other`, for the [`Fixture`].
    projects_ids: [ProjectId; 2],
    /// `late`, `today`, `child` and `later`, for the [`Fixture`].
    task_ids: [TaskId; 4],
    home: Option<ProjectId>,
    size: (u16, u16),
    theme: Option<Theme>,
    icons: bool,
    sidebar: Option<bool>,
    live: Option<Live>,
    server_api: Option<u32>,
    view: Option<View>,
    done: Option<CompletedFilter>,
    focus: Option<Focus>,
}

impl Fixture {
    /// `nudo` with tasks late, due today (with a subtask), next week, with no date and
    /// completed long ago; `other` with tasks due today and tomorrow; an empty inbox.
    pub(super) fn standard() -> Builder {
        let nudo = project("nudo", ProjectKind::Git);
        let other = project("other", ProjectKind::Git);
        let inbox = project("Inbox", ProjectKind::Inbox);
        let (n, o) = (nudo.project.id, other.project.id);

        let late = task("late one", n, Some("2026-10-15"), None);
        let today = task("due today", n, Some(TODAY), None);
        let child = task("a subtask", n, None, Some(today.id));
        let later = task("next week", n, Some("2026-10-24"), None);
        let someday = task("someday", n, None, None);
        let mut done = task("finished", n, None, None);
        done.completed_at = Some(local_noon("2026-10-01"));
        let elsewhere = task("other today", o, Some(TODAY), None);
        let tomorrow = task("tomorrow thing", o, Some("2026-10-20"), None);

        Builder {
            projects_ids: [n, o],
            task_ids: [late.id, today.id, child.id, later.id],
            projects: vec![nudo, other, inbox],
            tasks: vec![
                late, today, child, later, someday, done, elsewhere, tomorrow,
            ],
            home: Some(n),
            size: SIZE,
            theme: None,
            icons: false,
            sidebar: None,
            live: None,
            server_api: None,
            view: None,
            done: None,
            focus: None,
        }
    }

    /// Hands the app one message, as the input queue does once it lets it through.
    pub(super) fn update(&mut self, msg: Msg) -> Option<Effect> {
        update(&mut self.app, msg)
    }

    pub(super) fn press(&mut self, code: KeyCode) -> Option<Effect> {
        self.update(Msg::Key(key(code)))
    }

    /// The terminal changes size: the event loop tells the app whether the sidebar's
    /// column fits, and [`Self::screen`] draws at the new size.
    pub(super) fn resize(&mut self, width: u16, height: u16) {
        self.size = (width, height);
        self.app.set_sidebar_fits(width >= SIDEBAR_MIN_WIDTH);
    }

    /// The terminal's size, as (width, height).
    pub(super) fn size(&self) -> (u16, u16) {
        self.size
    }

    /// The screen at the terminal's size.
    pub(super) fn screen(&mut self) -> String {
        render(&mut self.app, self.size.0, self.size.1)
    }

    /// Moves the focus with the arrows, as the user does.
    pub(super) fn focus(&mut self, target: Focus) {
        for _ in 0..2 {
            if self.app.focus() == target {
                return;
            }
            let toward = match (self.app.focus(), target) {
                (Focus::Sidebar, _) | (Focus::List, Focus::Detail) => KeyCode::Right,
                _ => KeyCode::Left,
            };
            self.press(toward);
        }
        assert_eq!(self.app.focus(), target, "the arrows do not get there");
    }

    /// Presses `c` until completed tasks show as `done`, then clears the footer message
    /// that leaves.
    pub(super) fn show_done(&mut self, done: CompletedFilter) {
        for _ in 0..3 {
            if self.app.list().done() == done {
                break;
            }
            self.press(KeyCode::Char('c'));
        }
        assert_eq!(self.app.list().done(), done, "`c` skips it here");
        dismiss_status(&mut self.app);
    }

    /// Selects the header of a section with the keys: `Home`, then down to it.
    pub(super) fn select_header(&mut self, section: SectionKey) {
        self.press(KeyCode::Home);
        let header = |row: &Row| matches!(row, Row::Section { key, .. } if *key == section);
        while !header(&self.app.rows()[self.app.list().selected()]) {
            assert!(
                self.app.list().selected() + 1 < self.app.rows().len(),
                "no {section:?} header"
            );
            self.press(KeyCode::Down);
        }
    }
}

impl Builder {
    /// Appends projects, after the others in the server's order.
    pub(super) fn with_projects(mut self, projects: Vec<ProjectSummary>) -> Self {
        self.projects.extend(projects);
        self
    }

    /// Started outside any project: no home, and the Today view.
    pub(super) fn without_home(mut self) -> Self {
        self.home = None;
        self
    }

    /// The terminal's size, see [`Fixture::resize`].
    pub(super) fn with_size(mut self, width: u16, height: u16) -> Self {
        self.size = (width, height);
        self
    }

    pub(super) fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// The `tui.icons` setting on.
    pub(super) fn with_icons(mut self) -> Self {
        self.icons = true;
        self
    }

    /// The sidebar as the last session left it.
    pub(super) fn with_sidebar(mut self, shown: bool) -> Self {
        self.sidebar = Some(shown);
        self
    }

    pub(super) fn with_live(mut self, live: Live) -> Self {
        self.live = Some(live);
        self
    }

    pub(super) fn with_server_api(mut self, api: u32) -> Self {
        self.server_api = Some(api);
        self
    }

    pub(super) fn at_view(mut self, view: View) -> Self {
        self.view = Some(view);
        self
    }

    /// Completed tasks shown as `done`, see [`Fixture::show_done`].
    pub(super) fn with_done(mut self, done: CompletedFilter) -> Self {
        self.done = Some(done);
        self
    }

    pub(super) fn focused(mut self, focus: Focus) -> Self {
        self.focus = Some(focus);
        self
    }

    pub(super) fn build(self) -> Fixture {
        let [nudo, other] = self.projects_ids;
        let [late, today, child, later] = self.task_ids;
        let mut app = App::new(self.home, day(TODAY), "host:7878".into());
        if let Some(theme) = self.theme {
            app.set_theme(theme);
        }
        app.set_icons(self.icons);
        if let Some(shown) = self.sidebar {
            app.set_sidebar(shown);
        }
        let mut f = Fixture {
            app,
            nudo,
            other,
            late,
            today,
            child,
            later,
            size: self.size,
        };
        f.resize(self.size.0, self.size.1);
        if let Some(live) = self.live {
            f.app.set_live(live);
        }
        if let Some(api) = self.server_api {
            f.app.set_server_api(Some(api));
        }
        load(&mut f.app, self.projects, self.tasks);
        if let Some(view) = self.view {
            f.app.open_view(view);
        }
        if let Some(done) = self.done {
            f.show_done(done);
        }
        if let Some(focus) = self.focus {
            f.focus(focus);
        }
        f
    }
}

/// Loads projects and tasks as the worker does, with the older completed tasks counted
/// as the server would.
pub(super) fn load(app: &mut App, projects: Vec<ProjectSummary>, tasks: Vec<Task>) {
    let older = count_older(app.yesterday(), &tasks);
    Loaded::of(projects, tasks).with_older(older).apply(app);
}

/// Replaces the tasks and counts the older completed ones, as the server would.
pub(super) fn set_tasks(app: &mut App, tasks: Vec<Task>) {
    load(app, app.data().projects().to_vec(), tasks);
}

/// Reloads with the projects as `edit` leaves them, and the rest as it is.
pub(super) fn edit_projects(app: &mut App, edit: impl FnOnce(&mut Vec<ProjectSummary>)) {
    let mut projects = app.data().projects().to_vec();
    edit(&mut projects);
    let loaded =
        Loaded::of(projects, app.data().tasks().to_vec()).with_older(app.data().older().clone());
    loaded.apply(app);
}

/// Gives each project the stages `stages` says, as the server sends them, keyed by name.
pub(super) fn set_stages(app: &mut App, stages: &[(&str, Vec<nudo_core::model::StageDef>)]) {
    edit_projects(app, |projects| {
        for p in projects {
            if let Some((_, defs)) = stages.iter().find(|(name, _)| *name == p.project.name) {
                p.project.stages.clone_from(defs);
            }
        }
    });
}

/// Reloads with the server counting `older` completed tasks older than yesterday, more
/// than are loaded.
pub(super) fn set_older(app: &mut App, older: TaskCount) {
    Loaded::of(app.data().projects().to_vec(), app.data().tasks().to_vec())
        .with_older(older)
        .apply(app);
}

/// A count of older completed tasks: `total`, and per project.
pub(super) fn older(total: u64, by_project: &[(ProjectId, u64)]) -> TaskCount {
    TaskCount {
        total,
        by_project: by_project.iter().copied().collect(),
    }
}

fn count_older(yesterday: NaiveDate, tasks: &[Task]) -> TaskCount {
    let mut older = TaskCount::default();
    for t in tasks {
        if let Some(at) = t.completed_at
            && at.with_timezone(&chrono::Local).date_naive() < yesterday
        {
            older.total += 1;
            *older.by_project.entry(t.project_id).or_default() += 1;
        }
    }
    older
}

/// Clears the footer message as any key in the list does, with a key that does nothing
/// else.
pub(super) fn dismiss_status(app: &mut App) {
    let idle = key(KeyCode::F(12));
    assert_eq!(keymap::action(idle), None, "a key bound to nothing");
    assert_eq!(*app.modal(), Modal::None);
    assert_eq!(app.handle_key(idle), None);
}

/// The title of the selected task.
pub(super) fn selected_title(app: &App) -> Option<String> {
    app.selected_task().map(|t| t.title.clone())
}

/// Opens the search and types `text` in it; the search stays open.
pub(super) fn search(f: &mut Fixture, text: &str) {
    f.press(KeyCode::Char('s'));
    super::type_text(&mut f.app, text);
}

/// Searches for `text` and closes the search box, which keeps it.
pub(super) fn searched_for(f: &mut Fixture, text: &str) {
    search(f, text);
    f.press(KeyCode::Enter);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn the_standard_fixture_starts_on_its_home_project_at_the_first_task() {
    let f = fixture();
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(
        titles(&f.app),
        [
            "late one",
            "due today",
            "  a subtask",
            "next week",
            "someday"
        ]
    );
    assert_eq!(selected_title(&f.app).as_deref(), Some("late one"));
    assert_eq!(f.app.data().older().total, 1, "the one finished long ago");
    assert!(f.app.chrome().sidebar_fits());
}

#[test]
fn the_builder_gets_where_it_says_through_the_keys() {
    let f = Fixture::standard()
        .with_size(40, 20)
        .at_view(View::All)
        .with_done(CompletedFilter::All)
        .focused(Focus::Sidebar)
        .build();
    assert!(!f.app.chrome().sidebar_fits());
    assert_eq!(f.app.list().view(), View::All);
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert!(
        f.app.chrome().sidebar(),
        "too narrow for its column, the saved choice stays"
    );
    assert!(f.app.chrome().status().is_none());

    let f = Fixture::standard().without_home().build();
    assert_eq!(
        (f.app.list().view(), f.app.session().home_project()),
        (View::Today, None)
    );
}

#[test]
fn editing_the_projects_keeps_the_view_and_the_selection() {
    let mut f = fixture();
    f.press(KeyCode::Down);
    let selected = selected_title(&f.app);
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("first", ProjectKind::Dir));
    });
    assert_eq!(f.app.data().projects()[0].project.name, "first");
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(selected_title(&f.app), selected);
}

/// Makes the user `role` on `project`.
pub(in crate::tui) fn set_role(app: &mut App, project: ProjectId, role: nudo_core::model::Role) {
    let mut projects = app.data().projects().to_vec();
    for p in &mut projects {
        if p.project.id == project {
            p.project.role = role;
        }
    }
    let (tasks, older) = (app.data().tasks().to_vec(), app.data().older().clone());
    app.set_data(projects, tasks, older);
}

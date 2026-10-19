//! TUI state and key handling. No terminal or network here: keys turn into state
//! changes and [`Command`]s, which `tui::run` carries out against the server.

use std::collections::{HashMap, HashSet};

use chrono::{Days, NaiveDate};
use nudo_core::model::{ProjectKind, ProjectSummary, Task};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// Overdue and due today, every project.
    Today,
    /// Due after today, every project, grouped by date.
    Upcoming,
    /// Every project.
    All,
    Project(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionKey {
    Overdue,
    Today,
    Upcoming,
    Date(NaiveDate),
    NoDate,
    Completed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Section {
        key: SectionKey,
        title: String,
        count: usize,
        collapsed: bool,
    },
    Task {
        id: Uuid,
        depth: u8,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
    Add {
        project: Option<Uuid>,
        parent: Option<Uuid>,
        due_today: bool,
    },
    Title(Uuid),
    Due(Uuid),
    Search,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub kind: InputKind,
    pub text: String,
    /// Cursor position in characters.
    pub cursor: usize,
}

impl Input {
    fn new(kind: InputKind, text: &str) -> Self {
        Input {
            kind,
            text: text.to_string(),
            cursor: text.chars().count(),
        }
    }

    pub fn prompt(&self) -> &'static str {
        match self.kind {
            InputKind::Add {
                parent: Some(_), ..
            } => "New subtask",
            InputKind::Add { .. } => "New task",
            InputKind::Title(_) => "Title",
            InputKind::Due(_) => "Due (today, friday, +3d, 2026-10-20; empty clears)",
            InputKind::Search => "Search",
        }
    }

    /// Byte offset of the cursor.
    fn byte_at(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(i, _)| i)
    }

    /// Basic line editing. Returns false for keys it does not handle.
    fn edit(&mut self, key: KeyEvent) -> bool {
        let len = self.text.chars().count();
        match key.code {
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.text.clear();
                self.cursor = 0;
            }
            KeyCode::Char(c) => {
                let at = self.byte_at(self.cursor);
                self.text.insert(at, c);
                self.cursor += 1;
            }
            KeyCode::Backspace if self.cursor > 0 => {
                let at = self.byte_at(self.cursor - 1);
                self.text.remove(at);
                self.cursor -= 1;
            }
            KeyCode::Delete if self.cursor < len => {
                let at = self.byte_at(self.cursor);
                self.text.remove(at);
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(len),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = len,
            KeyCode::Backspace | KeyCode::Delete => {}
            _ => return false,
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Normal,
    Input(Input),
    ConfirmDelete { id: Uuid, title: String },
    Help,
}

/// Work for the server, produced by key handling.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Reload,
    SetDone(Uuid, bool),
    Add {
        project: Option<Uuid>,
        parent: Option<Uuid>,
        title: String,
        due_today: bool,
    },
    SetTitle(Uuid, String),
    /// Raw due text as typed; empty clears the date.
    SetDue(Uuid, String),
    EditNotes(Uuid),
    Delete(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Live {
    Connecting,
    Connected,
    Offline,
}

pub struct App {
    pub projects: Vec<ProjectSummary>,
    pub tasks: Vec<Task>,
    pub today: NaiveDate,
    pub view: View,
    pub home_project: Option<Uuid>,
    pub show_completed: bool,
    pub filter: String,
    pub collapsed: HashSet<(View, SectionKey)>,
    pub selected: usize,
    pub detail: bool,
    pub mode: Mode,
    /// Message for the footer; `true` marks an error.
    pub status: Option<(String, bool)>,
    pub live: Live,
    pub server_label: String,
    pub quit: bool,
}

impl App {
    pub fn new(home_project: Option<Uuid>, today: NaiveDate, server_label: String) -> Self {
        App {
            projects: Vec::new(),
            tasks: Vec::new(),
            today,
            view: home_project.map_or(View::Today, View::Project),
            home_project,
            show_completed: false,
            filter: String::new(),
            collapsed: HashSet::new(),
            selected: 0,
            detail: false,
            mode: Mode::Normal,
            status: None,
            live: Live::Connecting,
            server_label,
            quit: false,
        }
    }

    /// Replaces the data, keeping the selection on the same task when it still exists.
    pub fn set_data(&mut self, projects: Vec<ProjectSummary>, tasks: Vec<Task>) {
        let selected_id = self.selected_task().map(|t| t.id);
        self.projects = projects;
        self.tasks = tasks;
        if let View::Project(id) = self.view
            && !self.projects.iter().any(|p| p.project.id == id)
        {
            self.view = View::Today;
        }
        let rows = self.rows();
        match selected_id.and_then(|id| {
            rows.iter()
                .position(|r| matches!(r, Row::Task { id: t, .. } if *t == id))
        }) {
            Some(i) => self.selected = i,
            None if selected_id.is_none() => self.select_first_task(),
            None => self.selected = self.selected.min(rows.len().saturating_sub(1)),
        }
    }

    /// Puts the selection on the first task rather than on a section header, so the
    /// first key acts on a task.
    fn select_first_task(&mut self) {
        self.selected = self
            .rows()
            .iter()
            .position(|r| matches!(r, Row::Task { .. }))
            .unwrap_or(0);
    }

    /// Moves the selection to a task, if the current view shows it.
    pub fn select_task(&mut self, id: Uuid) {
        if let Some(i) = self
            .rows()
            .iter()
            .position(|r| matches!(r, Row::Task { id: t, .. } if *t == id))
        {
            self.selected = i;
        }
    }

    pub fn task(&self, id: Uuid) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn project_name(&self, id: Uuid) -> &str {
        self.projects
            .iter()
            .find(|p| p.project.id == id)
            .map_or("?", |p| p.project.name.as_str())
    }

    pub fn inbox(&self) -> Option<Uuid> {
        self.projects
            .iter()
            .find(|p| p.project.kind == ProjectKind::Inbox)
            .map(|p| p.project.id)
    }

    /// Views in sidebar order: the three smart views, the inbox, then projects.
    pub fn views(&self) -> Vec<View> {
        let mut views = vec![View::Today, View::Upcoming, View::All];
        let mut projects: Vec<_> = self.projects.iter().map(|p| &p.project).collect();
        projects.sort_by_key(|p| (p.kind != ProjectKind::Inbox, p.name.to_lowercase()));
        views.extend(projects.into_iter().map(|p| View::Project(p.id)));
        views
    }

    pub fn view_title(&self, view: View) -> String {
        match view {
            View::Today => "Today".into(),
            View::Upcoming => "Upcoming".into(),
            View::All => "All".into(),
            View::Project(id) => self.project_name(id).to_string(),
        }
    }

    /// Open tasks a view shows, for the sidebar counts.
    pub fn view_count(&self, view: View) -> usize {
        self.tasks
            .iter()
            .filter(|t| !t.is_completed() && self.in_view(t, view))
            .count()
    }

    fn in_view(&self, task: &Task, view: View) -> bool {
        match view {
            View::Today => task.due_date.is_some_and(|d| d <= self.today),
            View::Upcoming => task.due_date.is_some_and(|d| d > self.today),
            View::All => true,
            View::Project(id) => task.project_id == id,
        }
    }

    /// Whether a view mixes projects (so each task shows its project).
    pub fn is_global(&self) -> bool {
        !matches!(self.view, View::Project(_))
    }

    fn matches_filter(&self, task: &Task) -> bool {
        if self.filter.is_empty() {
            return true;
        }
        let needle = fold(&self.filter);
        fold(&task.title).contains(&needle) || fold(&task.notes_md).contains(&needle)
    }

    fn section_of(&self, task: &Task) -> SectionKey {
        if task.is_completed() {
            return SectionKey::Completed;
        }
        match task.due_date {
            None => SectionKey::NoDate,
            Some(d) if d < self.today => SectionKey::Overdue,
            Some(d) if d == self.today => SectionKey::Today,
            Some(d) if self.view == View::Upcoming => SectionKey::Date(d),
            Some(_) => SectionKey::Upcoming,
        }
    }

    pub fn section_title(&self, key: SectionKey) -> String {
        match key {
            SectionKey::Overdue => "Overdue".into(),
            SectionKey::Today => "Today".into(),
            SectionKey::Upcoming => "Upcoming".into(),
            SectionKey::NoDate => "No date".into(),
            SectionKey::Completed => "Completed".into(),
            SectionKey::Date(d) if Some(d) == self.today.checked_add_days(Days::new(1)) => {
                "Tomorrow".into()
            }
            SectionKey::Date(d) => d.format("%a %-d %b").to_string(),
        }
    }

    /// The list as shown: section headers, then their tasks with subtasks indented
    /// under the parent.
    pub fn rows(&self) -> Vec<Row> {
        let shown: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| self.show_completed || !t.is_completed())
            .filter(|t| self.in_view(t, self.view) && self.matches_filter(t))
            .collect();
        let ids: HashSet<Uuid> = shown.iter().map(|t| t.id).collect();
        let mut children: HashMap<Uuid, Vec<&Task>> = HashMap::new();
        let mut sections: HashMap<SectionKey, Vec<&Task>> = HashMap::new();
        for task in &shown {
            match task.parent_id.filter(|p| ids.contains(p)) {
                Some(parent) => children.entry(parent).or_default().push(task),
                None => sections
                    .entry(self.section_of(task))
                    .or_default()
                    .push(task),
            }
        }

        let mut keys: Vec<_> = sections.keys().copied().collect();
        keys.sort();
        let mut rows = Vec::new();
        for key in keys {
            let tasks = &sections[&key];
            let count = tasks
                .iter()
                .map(|t| 1 + children.get(&t.id).map_or(0, Vec::len))
                .sum();
            let collapsed = self.collapsed.contains(&(self.view, key));
            rows.push(Row::Section {
                key,
                title: self.section_title(key),
                count,
                collapsed,
            });
            if collapsed {
                continue;
            }
            for task in tasks {
                rows.push(Row::Task {
                    id: task.id,
                    depth: 0,
                });
                for child in children.get(&task.id).into_iter().flatten() {
                    rows.push(Row::Task {
                        id: child.id,
                        depth: 1,
                    });
                }
            }
        }
        rows
    }

    pub fn selected_task(&self) -> Option<&Task> {
        match self.rows().get(self.selected) {
            Some(Row::Task { id, .. }) => self.task(*id),
            _ => None,
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.rows().len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, len as isize - 1) as usize;
    }

    fn switch_view(&mut self, step: isize) {
        let views = self.views();
        let current = views.iter().position(|v| *v == self.view).unwrap_or(0) as isize;
        let next = (current + step).rem_euclid(views.len() as isize) as usize;
        self.set_view(views[next]);
    }

    fn set_view(&mut self, view: View) {
        self.view = view;
        self.detail = false;
        self.select_first_task();
    }

    fn toggle_section(&mut self, key: SectionKey) {
        let entry = (self.view, key);
        if !self.collapsed.remove(&entry) {
            self.collapsed.insert(entry);
        }
    }

    /// Project for a new task: the current project, else the selected task's, else the
    /// one of the starting directory; `None` means the inbox.
    fn target_project(&self) -> Option<Uuid> {
        match self.view {
            View::Project(id) => Some(id),
            _ => self
                .selected_task()
                .map(|t| t.project_id)
                .or(self.home_project),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<Command> {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return None;
        }
        match std::mem::replace(&mut self.mode, Mode::Normal) {
            Mode::Normal => self.normal_key(key),
            Mode::Help => None,
            Mode::ConfirmDelete { id, title } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => Some(Command::Delete(id)),
                KeyCode::Char('n') | KeyCode::Esc => None,
                _ => {
                    self.mode = Mode::ConfirmDelete { id, title };
                    None
                }
            },
            Mode::Input(input) => self.input_key(input, key),
        }
    }

    fn input_key(&mut self, mut input: Input, key: KeyEvent) -> Option<Command> {
        match key.code {
            KeyCode::Esc => {
                if input.kind == InputKind::Search {
                    self.filter.clear();
                }
                None
            }
            KeyCode::Enter => {
                let text = input.text.trim().to_string();
                match input.kind {
                    InputKind::Search => None,
                    InputKind::Add { .. } | InputKind::Title(_) if text.is_empty() => None,
                    InputKind::Add {
                        project,
                        parent,
                        due_today,
                    } => Some(Command::Add {
                        project,
                        parent,
                        title: text,
                        due_today,
                    }),
                    InputKind::Title(id) => Some(Command::SetTitle(id, text)),
                    InputKind::Due(id) => Some(Command::SetDue(id, text)),
                }
            }
            _ => {
                input.edit(key);
                if input.kind == InputKind::Search {
                    // Filter as you type.
                    self.filter = input.text.clone();
                    self.selected = 0;
                }
                self.mode = Mode::Input(input);
                None
            }
        }
    }

    fn normal_key(&mut self, key: KeyEvent) -> Option<Command> {
        self.status = None;
        let rows = self.rows();
        let row = rows.get(self.selected).cloned();
        let task = self.selected_task().cloned();

        match key.code {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Esc => {
                if self.detail {
                    self.detail = false;
                } else {
                    self.filter.clear();
                }
            }
            KeyCode::Char('j') | KeyCode::Down => self.move_selection(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_selection(-1),
            KeyCode::PageDown => self.move_selection(10),
            KeyCode::PageUp => self.move_selection(-10),
            KeyCode::Char('g') | KeyCode::Home => self.selected = 0,
            KeyCode::Char('G') | KeyCode::End => self.move_selection(isize::MAX / 2),
            KeyCode::Tab => self.switch_view(1),
            KeyCode::BackTab => self.switch_view(-1),
            KeyCode::Char('1') => self.set_view(View::Today),
            KeyCode::Char('2') => self.set_view(View::Upcoming),
            KeyCode::Char('3') => self.set_view(View::All),
            KeyCode::Char('4') => {
                if let Some(inbox) = self.inbox() {
                    self.set_view(View::Project(inbox));
                }
            }
            KeyCode::Char('0') => {
                if let Some(home) = self.home_project {
                    self.set_view(View::Project(home));
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('x') => match (row, task) {
                (Some(Row::Section { key: section, .. }), _) => self.toggle_section(section),
                (_, Some(_)) if key.code == KeyCode::Enter => self.detail = !self.detail,
                (_, Some(task)) => return Some(Command::SetDone(task.id, !task.is_completed())),
                _ => {}
            },
            KeyCode::Char('a') => {
                self.mode = Mode::Input(Input::new(
                    InputKind::Add {
                        project: self.target_project(),
                        parent: None,
                        due_today: self.view == View::Today,
                    },
                    "",
                ));
            }
            KeyCode::Char('A') => match task {
                Some(task) => {
                    let parent = task.parent_id.unwrap_or(task.id);
                    self.mode = Mode::Input(Input::new(
                        InputKind::Add {
                            project: Some(task.project_id),
                            parent: Some(parent),
                            due_today: false,
                        },
                        "",
                    ));
                }
                None => self.status = Some(("Select a task to add a subtask to it".into(), true)),
            },
            KeyCode::Char('e') => {
                if let Some(task) = task {
                    self.mode = Mode::Input(Input::new(InputKind::Title(task.id), &task.title));
                }
            }
            KeyCode::Char('d') => {
                if let Some(task) = task {
                    let current = task.due_date.map(|d| d.to_string()).unwrap_or_default();
                    self.mode = Mode::Input(Input::new(InputKind::Due(task.id), &current));
                }
            }
            KeyCode::Char('n') => {
                if let Some(task) = task {
                    return Some(Command::EditNotes(task.id));
                }
            }
            KeyCode::Char('D') => {
                if let Some(task) = task {
                    self.mode = Mode::ConfirmDelete {
                        id: task.id,
                        title: task.title.clone(),
                    };
                }
            }
            KeyCode::Char('c') => {
                self.show_completed = !self.show_completed;
                return Some(Command::Reload);
            }
            KeyCode::Char('/') => {
                self.mode = Mode::Input(Input::new(InputKind::Search, &self.filter));
            }
            KeyCode::Char('r') => return Some(Command::Reload),
            KeyCode::Char('?') => self.mode = Mode::Help,
            _ => {}
        }
        None
    }
}

/// Lowercase without accents, for forgiving search.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

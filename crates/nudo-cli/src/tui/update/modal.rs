//! Keys and pasted text while something is open over the panels: an input, a question, the
//! help, the project picker or the label picker. What is open is taken out of the app while
//! it handles the key, and put back while it stays open; what the component returns (its
//! `Outcome`) says which.

use nudo_core::model::{CommentId, ProjectId, StageId, TaskId};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use super::dashboard::{factory, labels};
use crate::error::Error;
use crate::tui::app::drafts::DraftKey;
use crate::tui::app::{App, Chip, ColorTarget, Input, InputKind, Modal};
use crate::tui::components::Outcome;
use crate::tui::components::color_picker::ColorPicker;
use crate::tui::components::confirm::Confirm;
use crate::tui::components::help::Help;
use crate::tui::components::label_picker::{LabelChange, LabelPicker, LabelPurpose};
use crate::tui::components::news::News;
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::components::versions::{Copied, Versions, VersionsAction};
use crate::tui::shared::at_date::{split_due, with_date_word};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::PAGE;
use crate::tui::shared::settings::Setting;

/// A key for what is open over the panels.
pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match app.take_modal() {
        Modal::None => None,
        Modal::Help(help) => {
            help_key(app, help, key);
            None
        }
        Modal::News(news) => {
            news_key(app, news, key);
            None
        }
        Modal::Versions(versions) => {
            versions_key(app, versions, key);
            None
        }
        Modal::Invitations(popup) => super::invitations::key(app, popup, key),
        Modal::Confirm(confirm) => confirm_key(app, confirm, key),
        Modal::SetUpFactory(question) => factory::set_up_key(app, question, key),
        Modal::SidebarSearch(search) => super::sidebar::search_key(app, search, key),
        Modal::Input(input) => input_key(app, input, key),
        Modal::Pick(picker) => pick_key(app, picker, key),
        Modal::Labels(picker) => labels_key(app, picker, key),
        Modal::AddLabels { input, picker } => add_labels_key(app, input, picker, key),
        Modal::Color { target, picker } => color_key(app, target, picker, key),
    }
}

/// Hands the key to the colour picker, then saves the colour chosen for the stage or the
/// label.
fn color_key(
    app: &mut App,
    target: ColorTarget,
    mut picker: ColorPicker,
    key: KeyEvent,
) -> Option<Effect> {
    match picker.handle_key(key) {
        Outcome::Submit(chosen) => match target {
            ColorTarget::Stage(project, stage) => factory::set_color(app, project, stage, chosen),
            ColorTarget::Label(label) => labels::set_color(app, label, chosen),
        },
        Outcome::Cancel => None,
        Outcome::Consumed | Outcome::Ignored => {
            app.open(Modal::Color { target, picker });
            None
        }
    }
}

/// Hands the key to the label picker, then saves the labels chosen for a task, if they
/// changed, or filters the list by those checked.
fn labels_key(app: &mut App, mut picker: LabelPicker, key: KeyEvent) -> Option<Effect> {
    match (picker.handle_key(key), picker.purpose()) {
        (Outcome::Submit(_), LabelPurpose::Filter) => {
            app.set_label_filter(&picker.checked());
            None
        }
        (Outcome::Submit(change), LabelPurpose::Task(_) | LabelPurpose::Tasks)
            if change.is_empty() =>
        {
            None
        }
        (Outcome::Submit(LabelChange { add, remove }), LabelPurpose::Tasks) => {
            // The range ends once its labels are sent; with `esc` it stays.
            app.clear_marked();
            Some(Effect::set_labels_many(app, picker.tasks(), add, remove))
        }
        (Outcome::Submit(LabelChange { add, remove }), LabelPurpose::Task(id)) => {
            Some(Effect::set_labels(app, id, add, remove))
        }
        // A draft is opened as `Modal::AddLabels`, never as this.
        (Outcome::Submit(_), LabelPurpose::Draft) => None,
        (Outcome::Cancel, _) => None,
        (Outcome::Consumed | Outcome::Ignored, _) => {
            app.open(Modal::Labels(picker));
            None
        }
    }
}

/// Opens the labels popup over the new-task `input`, which waits with its text, its focus
/// and its choices until the popup closes.
fn open_labels(app: &mut App, input: Input) {
    let labels = input
        .draft()
        .and_then(|draft| draft.labels.clone())
        .unwrap_or_default();
    let chosen = input.draft().map(|d| d.chosen.clone()).unwrap_or_default();
    let title = match &input.kind {
        InputKind::Edit { id, .. } => app.task(*id).map(|task| task.title.clone()),
        _ => None,
    };
    let picker = LabelPicker::draft(title.unwrap_or_else(|| input.prompt().0), labels, &chosen);
    app.open(Modal::AddLabels { input, picker });
}

/// Hands the key to the popup over the new-task input. `enter` gives the labels checked to
/// the input and `esc` leaves them as they were; either way the input comes back as it was
/// left, and nothing is written: a label created here exists once the task is saved.
fn add_labels_key(
    app: &mut App,
    mut input: Input,
    mut picker: LabelPicker,
    key: KeyEvent,
) -> Option<Effect> {
    match picker.handle_key(key) {
        Outcome::Submit(_) => {
            if let Some(draft) = input.draft_mut() {
                draft.set_chosen(&picker.checked());
            }
            app.open(Modal::Input(input));
        }
        Outcome::Cancel => app.open(Modal::Input(input)),
        Outcome::Consumed | Outcome::Ignored => app.open(Modal::AddLabels { input, picker }),
    }
    None
}

/// The help scrolls with the keys that scroll it, and any other key closes it.
fn help_key(app: &mut App, mut help: Help, key: KeyEvent) {
    if help.handle_key(key) == Outcome::Consumed {
        app.open(Modal::Help(help));
    }
}

/// The release notes scroll with the keys that scroll them, and `esc` and `enter` close them,
/// remembering the version they told about.
fn news_key(app: &mut App, mut news: News, key: KeyEvent) {
    if news.handle_key(key) == Outcome::Cancel {
        if let Some(version) = news.remember() {
            app.set_news_seen(version.to_owned());
        }
    } else {
        app.open(Modal::News(news));
    }
}

/// The versions scroll with the keys that scroll them, `y` copies the command that updates
/// them, `u` asks whether to update now, `r` whether to start nudo again, and `esc` and `enter` close them.
fn versions_key(app: &mut App, mut versions: Versions, key: KeyEvent) {
    match versions.handle_key(key) {
        Outcome::Cancel => {}
        Outcome::Submit(VersionsAction::Copy) => {
            copy_command(app, &versions);
            app.open(Modal::Versions(versions));
        }
        Outcome::Submit(VersionsAction::Update) => app.ask_upgrade(),
        Outcome::Submit(VersionsAction::Relaunch) => app.ask_relaunch(),
        Outcome::Consumed | Outcome::Ignored => app.open(Modal::Versions(versions)),
    }
}

/// Puts the command that updates on the clipboard, and says so.
pub(super) fn copy_command(app: &mut App, versions: &Versions) {
    if let Some(command) = versions.command() {
        app.copy_to_clipboard(command.to_owned());
        app.set_status(fl!("tui-versions-copied"), false);
    }
}

/// Puts what the mouse picked from the versions dialog on the clipboard, and says so.
pub(super) fn copy_picked(app: &mut App, copied: Copied) {
    let (text, notice) = match copied {
        Copied::Command(text) => (text, fl!("tui-versions-copied")),
        Copied::Part(text) => (text, fl!("tui-versions-copied-part")),
    };
    app.copy_to_clipboard(text);
    app.set_status(notice, false);
}

/// A yes sends the question's effect, and a no or `Esc` closes it.
fn confirm_key(app: &mut App, mut confirm: Confirm<Effect>, key: KeyEvent) -> Option<Effect> {
    match confirm.handle_key(key) {
        // The app's own to carry out: nothing is asked of the server.
        Outcome::Submit(Effect::OpenLink(url)) => {
            app.open_vetted(url);
            None
        }
        Outcome::Submit(effect) => {
            // The range is on its way out: what is left of it after a failure is not it.
            if matches!(effect, Effect::DeleteMany(_)) {
                app.clear_marked();
            }
            Some(effect)
        }
        Outcome::Cancel => None,
        Outcome::Consumed | Outcome::Ignored => {
            app.open(Modal::Confirm(confirm));
            None
        }
    }
}

/// Hands the key to the picker, then moves the task to the destination chosen or opens the
/// project, as the picker is for.
fn pick_key(app: &mut App, mut picker: Picker, key: KeyEvent) -> Option<Effect> {
    let before = picker.selected();
    let outcome = picker.handle_key(key);
    if picker.previews() && picker.selected() != before {
        app.preview_theme(match picker.selected() {
            Some(Destination::Theme(at)) => Some(at),
            _ => None,
        });
    }
    match outcome {
        Outcome::Submit(target) => chosen(app, picker.purpose(), target),
        Outcome::Cancel => {
            // Back to the theme in the config.
            app.preview_theme(None);
            None
        }
        Outcome::Consumed | Outcome::Ignored => {
            app.open(Modal::Pick(picker));
            None
        }
    }
}

/// What choosing `target` does, as the picker is for.
fn chosen(app: &mut App, purpose: &Purpose, target: Destination) -> Option<Effect> {
    match purpose {
        Purpose::Move { id, .. } => match target {
            Destination::Project(project) => Some(Effect::move_to(app, *id, project)),
            Destination::Parent(parent) => Some(Effect::reparent(app, *id, Some(parent))),
            Destination::TopLevel => Some(Effect::reparent(app, *id, None)),
            // Moving only offers places.
            Destination::Task(_)
            | Destination::Stage(_)
            | Destination::Theme(_)
            | Destination::FactoryLayout(_) => None,
        },
        Purpose::MoveMany { ids } => super::marked::move_many(app, ids, target),
        Purpose::DependOn { id, .. } => match target {
            Destination::Task(depends_on) => Some(Effect::AddDependency {
                task: *id,
                depends_on,
            }),
            // Depending only offers tasks.
            _ => None,
        },
        Purpose::StageTasks { project, stage, .. } => match target {
            Destination::Stage(to) => factory::delete_to(app, *project, *stage, to),
            // Deleting a stage only offers stages.
            _ => None,
        },
        Purpose::Theme => match target {
            Destination::Theme(at) => choose_theme(app, at),
            // Choosing a theme only offers themes.
            _ => None,
        },
        Purpose::FactoryLayout => {
            // It only offers layouts.
            if let Destination::FactoryLayout(layout) = target {
                app.choose_factory_layout(layout);
            }
            None
        }
    }
}

/// Saves the theme at `at` of the Settings tab's themes, which stays drawn until the
/// reload of the config file brings it. The one in use is left as it is.
fn choose_theme(app: &mut App, at: usize) -> Option<Effect> {
    let name = app.dashboard().settings().themes.get(at)?.name.clone();
    if name == app.dashboard().settings().theme.value {
        app.preview_theme(None);
        return None;
    }
    Some(Effect::SaveSetting {
        key: Setting::Theme.key(),
        value: name,
    })
}

/// Pasted text only means something in an input.
pub(super) fn paste(app: &mut App, text: &str) {
    let mut input = match app.take_modal() {
        Modal::Input(input) => input,
        Modal::SidebarSearch(mut search) => {
            search.field_mut().paste(text);
            search.text_changed();
            app.sidebar_to_top();
            app.open(Modal::SidebarSearch(search));
            return;
        }
        other => {
            app.open(other);
            return;
        }
    };
    let before = input.field.text().to_string();
    // As a typed character does, a paste goes to the text, and takes the focus back to it.
    input.focus_chip(None);
    input.field.paste(text);
    let typed = input.kind == InputKind::Search && input.field.text() != before;
    let filter = input.field.text().to_string();
    app.open(Modal::Input(input));
    if typed {
        app.search_typed(filter);
    }
}

/// Hands the key to the input, which is put back while it stays open.
fn input_key(app: &mut App, mut input: Input, key: KeyEvent) -> Option<Effect> {
    if more_pressed(app, &input, key) {
        open_labels(app, input);
        return None;
    }
    if input.draft().is_some() && row_key(app, &mut input, key) {
        app.open(Modal::Input(input));
        return None;
    }
    // While searching, the arrows move through the results.
    if input.kind == InputKind::Search
        && let Some(delta) = search_step(key.code)
    {
        app.move_selection(delta);
        app.open(Modal::Input(input));
        return None;
    }
    let before = input.field.text().to_string();
    match input.field.handle_key(key) {
        Outcome::Cancel => {
            if input.kind == InputKind::Search {
                app.cancel_search();
            }
            app.keep_draft(&input);
            None
        }
        Outcome::Submit(text) => {
            let draft = DraftKey::of(&input.kind);
            let effect = submit(app, input, text.clone());
            // The text stays until the write succeeds (`PendingWrite`).
            match (draft, &effect) {
                (Some(key), Some(_)) => app.store_draft(key, text),
                (Some(key), None) => app.drop_draft(key),
                (None, _) => {}
            }
            effect
        }
        Outcome::Consumed | Outcome::Ignored => {
            if input.kind == InputKind::Search && input.field.text() != before {
                app.search_typed(input.field.text().to_string());
            }
            app.open(Modal::Input(input));
            None
        }
    }
}

/// A key for the row of buttons below the new-task input, which the last frame drew
/// (`FrameMap::add_chips`). Returns whether the row took it: `tab` goes there from the
/// text, `shift+tab` from the text goes to the last button, and from the focused button
/// the arrows walk the row, `tab` and `shift+tab` go to the next or the previous one (the
/// ring closes at the text), `space` applies the button, `esc` goes back to the text, and
/// a character goes back to the text and is typed there. `enter` is left to the text, which adds the task.
fn row_key(app: &App, input: &mut Input, key: KeyEvent) -> bool {
    let chips = &app.frame_map().add_chips;
    // A button that is not on screen cannot hold the focus.
    let focus = input
        .chip_focus()
        .filter(|chip| chips.iter().any(|(_, drawn)| drawn == *chip))
        .cloned();
    input.focus_chip(focus.clone());
    let plain = !key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Some(focus) = focus else {
        let edge = match key.code {
            KeyCode::Tab => chips.first(),
            KeyCode::BackTab => chips.last(),
            _ => None,
        };
        if let Some((_, chip)) = edge.filter(|_| plain) {
            input.focus_chip(Some(chip.clone()));
            return true;
        }
        return false;
    };
    match key.code {
        KeyCode::Enter => false,
        KeyCode::Esc => {
            input.focus_chip(None);
            true
        }
        KeyCode::Tab | KeyCode::BackTab => {
            let at = chips.iter().position(|(_, chip)| *chip == focus);
            let to = match (key.code, at) {
                (KeyCode::Tab, Some(i)) => chips.get(i + 1),
                (_, Some(i)) => i.checked_sub(1).and_then(|before| chips.get(before)),
                (_, None) => None,
            };
            input.focus_chip(to.map(|(_, chip)| chip.clone()));
            true
        }
        KeyCode::Char(' ') if plain => {
            apply_chip(input, &focus);
            true
        }
        KeyCode::Char(_) if plain => {
            input.focus_chip(None);
            false
        }
        code => {
            if plain {
                match step(chips, &focus, code) {
                    Step::To(chip) => input.focus_chip(Some(chip)),
                    Step::Text => input.focus_chip(None),
                    Step::Stay => {}
                }
            }
            true
        }
    }
}

/// Whether `key` is `space` on the focused «more…» button, which the last frame drew: it
/// opens the labels popup instead of changing the input.
fn more_pressed(app: &App, input: &Input, key: KeyEvent) -> bool {
    input.draft().is_some()
        && input.chip_focus() == Some(&Chip::More)
        && key.code == KeyCode::Char(' ')
        && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        && (app.frame_map().add_chips.iter()).any(|(_, chip)| *chip == Chip::More)
}

/// Where an arrow or `home`/`end` leads from a button of the row.
enum Step {
    To(Chip),
    /// Up from the first row.
    Text,
    /// Nowhere: the end of the row, or a key that moves nothing.
    Stay,
}

/// Where `code` leads from `from`: left and right walk the row without wrapping, up and
/// down go to the row above or below, to the button nearest the same column, and up from
/// the first row goes back to the text.
fn step(chips: &[(Rect, Chip)], from: &Chip, code: KeyCode) -> Step {
    let Some(index) = chips.iter().position(|(_, chip)| chip == from) else {
        return Step::Stay;
    };
    let area = chips[index].0;
    let next = match code {
        KeyCode::Left => index.checked_sub(1),
        KeyCode::Right => Some(index + 1),
        KeyCode::Home => Some(0),
        KeyCode::End => Some(chips.len() - 1),
        KeyCode::Up | KeyCode::Down => {
            let target = if code == KeyCode::Up {
                match area.y.checked_sub(1) {
                    Some(y) if chips.iter().any(|(rect, _)| rect.y == y) => Some(y),
                    _ => return Step::Text,
                }
            } else {
                Some(area.y + 1)
            };
            target.and_then(|y| {
                chips
                    .iter()
                    .enumerate()
                    .filter(|(_, (rect, _))| rect.y == y)
                    .min_by_key(|(_, (rect, _))| rect.x.abs_diff(area.x))
                    .map(|(i, _)| i)
            })
        }
        _ => None,
    };
    match next.and_then(|i| chips.get(i)) {
        Some((_, chip)) => Step::To(chip.clone()),
        None => Step::Stay,
    }
}

/// Writes the date of `chip` at the end of the text of the new-task input, or checks or
/// unchecks the label it stands for.
fn apply_chip(input: &mut Input, chip: &Chip) {
    match (chip, chip.word()) {
        (Chip::Label(name), _) => {
            if let Some(draft) = input.draft_mut() {
                draft.toggle(name);
            }
        }
        (_, Some(word)) => {
            let text = with_date_word(input.field.text(), &word);
            input.field.set_text(&text);
        }
        // Opening the popup needs the whole app: see `more_pressed` and `click_chip`.
        (_, None) => {}
    }
}

/// A click on a button of the row: does what `space` does, and leaves the focus where it
/// was.
pub(super) fn click_chip(app: &mut App, chip: &Chip) {
    if let Modal::Input(mut input) = app.take_modal() {
        if *chip == Chip::More {
            input.focus_chip(Some(Chip::More));
            open_labels(app, input);
            return;
        }
        apply_chip(&mut input, chip);
        app.open(Modal::Input(input));
    }
}

/// What Enter does with the text of `input`, trimmed. The add input is still open here
/// (it closes as its task goes out), and the others close.
fn submit(app: &mut App, input: Input, text: String) -> Option<Effect> {
    match input.kind {
        InputKind::Search => None,
        InputKind::Add { .. }
        | InputKind::Title(_)
        | InputKind::ProjectName(_)
        | InputKind::NewStage(..)
        | InputKind::LabelName(_)
        | InputKind::ServerUrl
        | InputKind::Comment(_)
        | InputKind::Reply(_)
        | InputKind::EditComment(_)
            if text.trim().is_empty() =>
        {
            None
        }
        InputKind::Add {
            project,
            parent,
            due_today,
            ref draft,
            ..
        } => {
            // Kept open here: it closes once the effect goes out (`take_added`),
            // and a failure brings the text back (`restore_added`).
            let labels = draft.chosen.clone();
            let effect = add(app, project, parent, due_today, labels, &text);
            app.open(Modal::Input(input));
            effect
        }
        InputKind::Edit { id, ref draft, .. } => {
            // Closed unless it cannot be saved, when the footer says why.
            match super::edit_row::submit(app, id, draft, &text) {
                Ok(effect) => effect,
                Err(()) => {
                    app.open(Modal::Input(input));
                    None
                }
            }
        }
        InputKind::Title(id) => Some(Effect::SetTitle(id, text)),
        InputKind::Due(id) => set_due(app, id, &text),
        InputKind::Notes(id) => set_notes(app, id, text),
        InputKind::Comment(id) => Some(Effect::AddComment {
            id,
            ready: app
                .task(id)
                .is_some_and(|t| t.stage == Some(StageId::READY)),
            author: app.author().to_string(),
            body: text,
            reply_to: None,
            released: false,
        }),
        InputKind::Reply(comment) => reply(app, comment, text),
        InputKind::EditComment(id) => app.comment_edit(id, text),
        InputKind::ProjectName(id) => Some(Effect::RenameProject(id, text)),
        InputKind::StageName(project, id) => factory::set_name(app, project, id, &text),
        InputKind::NewStage(project, after) => factory::add(app, project, after, &text),
        InputKind::LabelName(id) => labels::set_name(app, id, &text),
        InputKind::ServerUrl => Some(Effect::SaveServer { url: text }),
        InputKind::BackupDir => Some(Effect::SaveBackupDir { dir: text }),
        InputKind::Author => Some(Effect::SaveSetting {
            key: Setting::Author.key(),
            value: text,
        }),
        InputKind::BackupNumber(setting) => Some(Effect::SaveSetting {
            key: setting.key(),
            value: text.trim().to_owned(),
        }),
    }
}

/// The reply `text` makes to `comment`, or nothing when a reload took the comment away.
fn reply(app: &App, comment: CommentId, text: String) -> Option<Effect> {
    let task = app.comment(comment)?.task_id;
    Some(Effect::AddComment {
        id: task,
        ready: app
            .task(task)
            .is_some_and(|t| t.stage == Some(StageId::READY)),
        author: app.author().to_string(),
        body: text,
        reply_to: Some(comment),
        released: false,
    })
}

/// The task the add input asks for, with a date typed after `@` winning over the view's
/// today; or none, saying why in the footer.
fn add(
    app: &mut App,
    project: Option<ProjectId>,
    parent: Option<TaskId>,
    due_today: bool,
    labels: Vec<String>,
    text: &str,
) -> Option<Effect> {
    let today = app.today();
    match split_due(text, today) {
        Ok((title, _)) if title.is_empty() => {
            app.set_status(fl!("tui-error-title-empty"), true);
            None
        }
        Ok((title, due)) => Some(Effect::Add {
            project: project.or(app.inbox()),
            parent,
            title,
            due: due.or(due_today.then_some(today)),
            labels,
        }),
        Err(e) => {
            app.set_status(Error::from(e).localized(), true);
            None
        }
    }
}

/// The due date typed for a task, with an optional time; empty clears it. The field
/// writes the whole value: a date without a time removes the time.
fn set_due(app: &mut App, id: TaskId, text: &str) -> Option<Effect> {
    if text.is_empty() {
        return Some(Effect::set_due_at(app, id, None, None));
    }
    match nudo_core::due::parse_due_at(text, app.today()) {
        Ok((due, time)) => Some(Effect::set_due_at(app, id, Some(due), time)),
        Err(e) => {
            app.set_status(Error::from(e).localized(), true);
            None
        }
    }
}

/// The notes typed for a task, if they changed.
fn set_notes(app: &mut App, id: TaskId, text: String) -> Option<Effect> {
    match app.task(id) {
        None => {
            app.set_status(fl!("tui-error-task-not-found"), true);
            None
        }
        Some(task) if task.notes_md == text => None,
        Some(_) => Some(Effect::set_notes(app, id, text)),
    }
}

/// How far a key moves the selection through the results of a search, if it is one of
/// the keys that do.
fn search_step(code: KeyCode) -> Option<isize> {
    match code {
        KeyCode::Up => Some(-1),
        KeyCode::Down => Some(1),
        KeyCode::PageUp => Some(-PAGE),
        KeyCode::PageDown => Some(PAGE),
        _ => None,
    }
}

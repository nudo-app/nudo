//! The queue of keys, pastes and clicks that wait for the worker: what goes through at
//! once, what waits for the write before it, and what is dropped (see [`super::worker`]).

use std::collections::VecDeque;
use std::time::Instant;

use super::worker::Worker;
use super::write::{self, Unseen};
use crate::error::Result;
use crate::tui::app::{self, App, LoadState};
use crate::tui::shared::effect::{Answer, Effect, InEditor};
use crate::tui::shared::msg::Msg;
use crate::tui::update::update;

/// Keys, pastes and clicks in the order they came. They go through as soon as they can, and once
/// one has to wait the ones behind it wait too, or they would act on another task. A `space`
/// on the task being toggled, with nothing waiting, is dropped rather than queued.
#[derive(Default)]
pub struct InputQueue {
    events: VecDeque<Waiting>,
    /// A write that ended after the key that ended the session was pressed, so with
    /// nobody looking at the footer, or that the session did not wait for.
    unseen: Option<Unseen>,
    /// A second `ctrl+c` came while a write was on its way: leave without waiting for it.
    abandon: bool,
    /// A key that would have written was dropped after a failure or by leaving at once,
    /// so something the user asked for was never sent.
    dropped: bool,
    /// An update, or a relaunch, was confirmed and waits for the writes before it: the keys
    /// behind it wait too, as it replaces the TUI.
    upgrading: Option<Restart>,
}

/// What replaces the TUI once the writes before it are safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restart {
    /// Update nudo and nudod, then start nudo again.
    Upgrade,
    /// Start nudo again: another process already updated it.
    Relaunch,
}

struct Waiting {
    msg: Msg,
    /// How many writes had failed when it came.
    failures: u64,
    /// The answer to an invitation it gave to what was on screen when it came.
    seen: Option<Answer>,
}

impl InputQueue {
    pub fn push(&mut self, msg: Msg, worker: &Worker, app: &App) {
        // A click acts on the frame the user sees, so none is held for later.
        if matches!(msg, Msg::Mouse(..)) && !app.session().is_ready() {
            return;
        }
        // While the first data loads, keys are held and run once it arrives. If the
        // load failed there is nothing to act on, so only the way out and `r` stay.
        if app.session().load_state().is_failed()
            && !matches!(&msg, Msg::Key(key) if app.key_works_at_start(*key))
        {
            return;
        }
        // `ctrl+c` always acts, so it must not wait behind keys held for the first data.
        // Once ready, keys queued behind a save stay: quitting waits for the save and
        // they are part of it.
        if *app.session().load_state() == LoadState::Loading
            && matches!(&msg, Msg::Key(key) if app::is_interrupt(*key))
        {
            self.events.clear();
        }
        // The user is stuck behind a write that does not end.
        if worker.writing()
            && matches!(&msg, Msg::Key(key) if app::is_interrupt(*key))
            && self
                .events
                .iter()
                .any(|waiting| matches!(&waiting.msg, Msg::Key(key) if app::is_interrupt(*key)))
        {
            self.abandon = true;
            self.unseen = Some(Unseen::OutcomeUnknown);
            self.dropped |= app.reorder_pending()
                || self
                    .events
                    .iter()
                    .any(|waiting| may_write(&waiting.msg, app));
            self.events.clear();
            return;
        }
        if repeats_toggle(&msg, self.events.is_empty(), worker, app) {
            return;
        }
        let seen = app.answer_on_screen(&msg);
        self.events.push_back(Waiting {
            msg,
            failures: worker.failures(),
            seen,
        });
    }

    /// Handles what can go through. `edit` opens the editor on the notes or the comment
    /// and returns the text if it changed. Returns whether any message was handled, so the
    /// screen may have changed.
    pub fn drain(
        &mut self,
        worker: &mut Worker,
        app: &mut App,
        mut edit: impl FnMut(&App, InEditor) -> Result<Option<String>>,
    ) -> bool {
        if self.abandon {
            app.quit();
            return true;
        }
        let mut handled = false;
        self.drop_unstartable(app);
        while !app.session().quitting() {
            if self.send_due_reorder(worker, app, &mut edit) {
                continue;
            }
            let Some(waiting) = self.next_ready(worker, app) else {
                break;
            };
            handled = true;
            if answers_unseen(&waiting, app) {
                continue;
            }
            let Waiting { msg, failures, .. } = waiting;
            let effect = update(app, msg);
            if app.session().quitting() && worker.failures() > failures {
                self.unseen = worker.last_failure().map(Unseen::Failed);
            }
            self.dispatch(effect, worker, app, &mut edit);
        }
        handled
    }

    /// The first load failed: what was held while it ran has nothing to act on.
    fn drop_unstartable(&mut self, app: &App) {
        if app.session().load_state().is_failed() {
            self.events.retain(
                |waiting| matches!(&waiting.msg, Msg::Key(key) if app.key_works_at_start(*key)),
            );
        }
    }

    /// Sends the moves made with `J`/`K` that are due, if the worker is free. A key that
    /// writes or quits goes after them, so they are due at once when one is next.
    /// Returns whether it sent one.
    fn send_due_reorder(
        &mut self,
        worker: &mut Worker,
        app: &mut App,
        edit: &mut impl FnMut(&App, InEditor) -> Result<Option<String>>,
    ) -> bool {
        if worker.busy() {
            return false;
        }
        if self
            .events
            .front()
            .is_some_and(|waiting| needs_reorders(&waiting.msg, app))
        {
            app.flush_reorders(Instant::now());
        }
        let Some(effect) = app.reorder_due(Instant::now()) else {
            return false;
        };
        self.send(effect, worker, app, edit);
        true
    }

    /// The next message, taken off the queue, unless it has to wait.
    fn next_ready(&mut self, worker: &Worker, app: &App) -> Option<Waiting> {
        if self.upgrading.is_some() {
            return None;
        }
        let waiting = self.events.front()?;
        if must_wait(&waiting.msg, worker, app) {
            return None;
        }
        self.events.pop_front()
    }

    /// Carries out what handling a message asked for.
    fn dispatch(
        &mut self,
        effect: Option<Effect>,
        worker: &mut Worker,
        app: &mut App,
        edit: &mut impl FnMut(&App, InEditor) -> Result<Option<String>>,
    ) {
        match effect {
            // Reloads coalesce: a held key going through the views asks for many.
            Some(Effect::Reload) => {
                if matches!(app.session().load_state(), LoadState::Failed(_)) {
                    worker.retry();
                } else {
                    worker.reload();
                }
            }
            Some(Effect::Upgrade) => self.upgrading = Some(Restart::Upgrade),
            Some(Effect::Relaunch) => self.upgrading = Some(Restart::Relaunch),
            Some(effect) => self.send(effect, worker, app, edit),
            None => {}
        }
    }

    /// What was confirmed to replace the TUI, once it can go ahead: nothing is on its way to
    /// the server, and the moves made with `J`/`K` have been sent. Until then it asks for
    /// what is missing and gives `None`; once it gives it, it is not asked again.
    pub fn upgrade_ready(&mut self, worker: &mut Worker, app: &mut App) -> Option<Restart> {
        let restart = self.upgrading?;
        if worker.busy() {
            return None;
        }
        app.flush_reorders(Instant::now());
        if let Some(effect) = app.reorder_due(Instant::now()) {
            let pending = write::begin(app, &effect);
            worker.write(effect, pending, app);
            return None;
        }
        self.upgrading = None;
        Some(restart)
    }

    /// Sends an effect that may write. Only with [`Worker::busy`] false. The editor runs
    /// here, as it needs the terminal, and only text that changed goes to the worker.
    fn send(
        &mut self,
        effect: Effect,
        worker: &mut Worker,
        app: &mut App,
        edit: impl FnOnce(&App, InEditor) -> Result<Option<String>>,
    ) {
        let effect = match effect {
            Effect::EditInEditor(what) => match write::from_editor(app, what, edit) {
                Some(effect) => effect,
                None => return,
            },
            effect => effect,
        };
        let pending = write::begin(app, &effect);
        worker.write(effect, pending, app);
        // It may have failed without leaving, with the thread gone.
        if worker.take_failed() {
            self.write_failed(app);
        }
    }

    /// A write or its reload failed: what was typed after it counted on it, and retrying each
    /// against a server that does not answer would take a timeout per key. Only the way
    /// out stays: `ctrl+c`, or a key that quits now and is next, as behind other keys it
    /// may have been meant as text for an input they open. The moves made with `J`/`K` and
    /// not sent yet go too, and their tasks go back to where they were.
    pub fn write_failed(&mut self, app: &mut App) {
        // What the update was to save did not get saved.
        self.upgrading = None;
        let mut first = true;
        let mut dropped = false;
        self.events.retain(|waiting| {
            let keep = matches!(
                &waiting.msg,
                Msg::Key(key) if app::is_interrupt(*key) || (first && app.key_quits(*key))
            );
            first = false;
            dropped |= !keep && may_write(&waiting.msg, app);
            keep
        });
        let dropped = app.drop_reorders() || dropped;
        // Each failure starts over: what an earlier one dropped was in plain sight.
        self.dropped = dropped;
    }

    /// What the app should say on the way out, if anything: why a write failed with nobody
    /// looking, or that the outcome of one is unknown, and what was never sent.
    pub fn parting_failure(&self, app: &App) -> Option<String> {
        let unseen = self.unseen.as_ref()?;
        Some(write::parting_message(unseen, self.dropped, app.modal()))
    }

    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.events.len()
    }
}

/// Whether the message would answer an invitation otherwise than it did when it came: a
/// reload, or a key before it, changed what the popup has, or closed it. It is dropped, so
/// that nothing the user did not see is accepted or declined, and the popup stays as it is.
fn answers_unseen(waiting: &Waiting, app: &App) -> bool {
    let now = app.answer_now(&waiting.msg);
    (waiting.seen.is_some() || now.is_some()) && waiting.seen != now
}

/// Whether the message would write as things are now: a key that may write, or a click
/// that takes a label off the open task.
fn may_write(msg: &Msg, app: &App) -> bool {
    match msg {
        Msg::Key(key) => app.key_may_write(*key),
        Msg::Mouse(event, _) => app.mouse_may_write(*event),
        Msg::Paste(_) => false,
    }
}

/// Whether the message must find the moves made with `J`/`K` on the server: one that
/// writes, or a key that leaves.
fn needs_reorders(msg: &Msg, app: &App) -> bool {
    may_write(msg, app) || matches!(msg, Msg::Key(key) if app.key_quits(*key))
}

/// Whether the message is a `space` on the task whose toggle is still on its way, with
/// nothing `waiting` before it: a key held down repeats, and each press would flip the
/// task back. Behind other messages it is kept, as one of them may open an input it is
/// text for.
fn repeats_toggle(msg: &Msg, nothing_waiting: bool, worker: &Worker, app: &App) -> bool {
    let Msg::Key(key) = msg else {
        return false;
    };
    nothing_waiting
        && worker
            .toggling()
            .is_some_and(|id| app.toggle_target(*key) == Some(id))
}

fn must_wait(msg: &Msg, worker: &Worker, app: &App) -> bool {
    // Before the first data, only a quit or `r` at the front acts; behind a held key it
    // may be text for an input that key opens.
    if !app.session().is_ready() {
        return !matches!(msg, Msg::Key(key) if app.key_works_at_start(*key));
    }
    if !worker.busy() {
        return false;
    }
    // Leaving needs no reload, only that the write is safe, and that the moves made with
    // `J`/`K` have gone, which waits for the worker to be free.
    match msg {
        Msg::Key(key) if app.key_quits(*key) => worker.writing() || app.reorder_pending(),
        _ => may_write(msg, app),
    }
}

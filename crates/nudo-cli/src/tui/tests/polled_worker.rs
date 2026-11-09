//! A worker whose answers come through a channel of its own, for the tests that take them
//! in at their own pace instead of running the event loop.

use std::ops::{Deref, DerefMut};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use crate::client::Client;
use crate::tui::app::App;
use crate::tui::runtime::worker::{Request, Response, Worker};

/// A [`Worker`] and the channel its answers come through, which [`Self::poll`] takes in as
/// the event loop takes in the background channel. Everything else is the worker's.
pub(in crate::tui) struct PolledWorker {
    worker: Worker,
    /// Gone once its sender is: the thread is dead, and that was told.
    responses: Option<Receiver<Response>>,
}

impl PolledWorker {
    /// Over a real worker thread on `client`.
    pub(in crate::tui) fn spawn(client: Client) -> Self {
        let (answers, responses) = mpsc::channel();
        Self {
            worker: Worker::spawn(client, answers),
            responses: Some(responses),
        }
    }

    /// Takes in what has arrived, and then sends what is due, as the event loop does each
    /// time it wakes up. A sender dropped stands for the thread's end: it is told once, as
    /// the thread tells it. Returns whether the screen may have changed.
    pub(in crate::tui) fn poll(&mut self, app: &mut App) -> bool {
        let mut changed = false;
        while let Some(responses) = &self.responses {
            match responses.try_recv() {
                Ok(response) => changed |= self.worker.receive(response, app),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.responses = None;
                    changed |= self.worker.receive(Response::Gone, app);
                }
            }
        }
        let due = self.worker.send_due(app);
        changed || due
    }
}

impl Deref for PolledWorker {
    type Target = Worker;

    fn deref(&self) -> &Worker {
        &self.worker
    }
}

impl DerefMut for PolledWorker {
    fn deref_mut(&mut self) -> &mut Worker {
        &mut self.worker
    }
}

/// A worker whose thread is the test: it takes the requests off the first channel and
/// sends the answers down the second.
pub(in crate::tui) fn fake_channels() -> (PolledWorker, Receiver<Request>, Sender<Response>) {
    let (worker, requests) = Worker::channels();
    let (answers, responses) = mpsc::channel();
    let worker = PolledWorker {
        worker,
        responses: Some(responses),
    };
    (worker, requests, answers)
}

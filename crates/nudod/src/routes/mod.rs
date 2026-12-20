//! The handlers, one module per area. `router()` in the crate root maps them to routes.

pub(crate) mod comments;
pub(crate) mod dependencies;
pub(crate) mod devices;
mod event_feed;
pub(crate) mod events;
pub(crate) mod labels;
pub(crate) mod links;
pub(crate) mod members;
pub(crate) mod projects;
pub(crate) mod server;
pub(crate) mod tasks;
pub(crate) mod users;

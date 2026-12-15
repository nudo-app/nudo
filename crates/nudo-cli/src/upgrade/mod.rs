//! `nudo upgrade` (ADR 0167): what to run to update `nudo` and `nudod` through the channel
//! that installed them, how to run it, and what Windows needs because it cannot replace a
//! running executable.
//!
//! - [`plan`] is pure: channel, system and what is installed in, the steps out.
//! - [`run`] runs the steps with the terminal's own handles, downloads the installers and
//!   restarts the server.
//! - [`windows`] renames the running `nudo.exe` out of the way and deletes it later.

pub(crate) mod plan;
pub(crate) mod run;
pub(crate) mod windows;

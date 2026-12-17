//! `nudo uninstall`: what to remove to take `nudo` and `nudod` away through the channel
//! that installed each, and how Windows lets the running `nudo.exe` go.
//!
//! - [`plan`] is pure: what is installed where in, the steps out.
//! - [`windows`] builds and starts the PowerShell that deletes `nudo.exe` after it exits.

pub(crate) mod plan;
pub(crate) mod windows;

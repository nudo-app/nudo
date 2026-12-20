//! `nudo user invite|ls`: the users of the server (ADR 2026-12-20, users join an instance by
//! invitation). `invite` creates the code that makes a new user, for the admin; `ls` lists
//! who is on the server.

use chrono::{DateTime, Utc};
use nudo_core::api::{API_VERSION_REMOVE_USER, API_VERSION_USERS, PairLink, User};
use nudo_core::model::SHORT_ID_LEN;
use nudo_core::text::escape_line;
use serde::Serialize;

use super::Ctx;
use super::devices::{code_text, when};
use crate::cli::{UserAction, UserArgs};
use crate::error::Result;
use crate::output::{JsonOutput, Style};
use crate::width::{display_width, pad_to_width};

/// `nudo user invite`: the code that creates the user, and the link that carries it.
#[derive(Serialize)]
pub(crate) struct InvitationOutput {
    pub(crate) user_name: String,
    /// As people read it, `ABCD-EFGH`.
    pub(crate) code: String,
    pub(crate) expires_at: DateTime<Utc>,
    /// `nudo://pair?server=…&code=…`, what the QR code holds.
    pub(crate) link: String,
}

impl JsonOutput for InvitationOutput {}

/// `nudo user rm`: the user that was removed.
#[derive(Serialize)]
pub(crate) struct UserRemoved {
    pub(crate) user: User,
}

impl JsonOutput for UserRemoved {}

impl Ctx<'_> {
    pub(crate) fn user(&self, args: &UserArgs) -> Result<()> {
        self.client.require_api_version(API_VERSION_USERS)?;
        match &args.action {
            UserAction::Invite { name } => self.user_invite(name),
            UserAction::Ls => self.user_ls(),
            UserAction::Rm { user } => self.user_rm(user),
        }
    }

    fn user_invite(&self, name: &str) -> Result<()> {
        let invitation = self.client.invite_user(name)?;
        let server = self.client.server();
        let link = PairLink::new(server, &invitation.code).to_uri();
        let out = InvitationOutput {
            user_name: name.trim().to_string(),
            code: invitation.code,
            expires_at: invitation.expires_at,
            link,
        };
        self.emit(&out, || {
            let headline = fl!(
                "cli-invitation-code",
                name = escape_line(&out.user_name).into_owned(),
                when = when(out.expires_at)
            );
            code_text(headline, &out.code, &out.link, server, &self.style)
        })
    }

    fn user_rm(&self, wanted: &str) -> Result<()> {
        self.client.require_api_version(API_VERSION_REMOVE_USER)?;
        let user = self.find_user(wanted)?;
        self.client.remove_user(user.id)?;
        let out = UserRemoved { user };
        self.emit(&out, || {
            fl!(
                "cli-user-removed",
                user = self.style.bold(&escape_line(&out.user.name))
            )
        })
    }

    fn user_ls(&self) -> Result<()> {
        let users = self.client.users()?;
        self.emit(&users, || user_list(&users, &self.style))
    }
}

/// `nudo user ls`: one line per user, the end of their ID, their name and a mark on the admin.
fn user_list(users: &[User], style: &Style) -> String {
    let width = users
        .iter()
        .map(|u| display_width(&escape_line(&u.name)))
        .max()
        .unwrap_or(0);
    let lines: Vec<String> = users
        .iter()
        .map(|u| {
            let id = u.id.to_string();
            let mut parts = vec![
                style.dim(&id[id.len() - SHORT_ID_LEN..]),
                pad_to_width(&escape_line(&u.name), width),
            ];
            if u.is_admin {
                parts.push(style.bold(&fl!("cli-user-admin")));
            }
            parts.join("  ").trim_end().to_string()
        })
        .collect();
    lines.join("\n")
}

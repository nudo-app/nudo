//! `nudo project share|unshare|members`: who a project is shared with (ADR 2026-12-20, users
//! join an instance by invitation). The owner removes a member, and a member can remove
//! themself to leave. Sharing invites the user, who answers with `nudo project
//! invitations|accept|decline` (ADR 2026-12-25, sharing a project invites the user).

use std::io::{IsTerminal, stderr, stdin, stdout};

use nudo_core::api::{
    API_VERSION_MEMBERS, API_VERSION_PROJECT_INVITATIONS, AcceptInvitation, AddMember,
    ProjectInvitation, ProjectMember, User,
};
use nudo_core::model::{Project, ProjectId, Role, SHORT_ID_LEN};
use nudo_core::text::escape_line;
use serde::Serialize;
use uuid::Uuid;

use super::Ctx;
use super::devices::when;
use super::projects::confirm;
use crate::cli::{ProjectAction, ProjectArgs, ShareRole};
use crate::error::{Error, Result};
use crate::i18n::project_name;
use crate::output::{JsonOutput, Style, is_no_folder_key};
use crate::width::{display_width, pad_to_width};

/// The fewest characters of the end of an ID that name a user.
const MIN_ID_FRAGMENT: usize = 4;

/// `nudo project share`: the member that was added, and the project they were added to.
#[derive(Serialize)]
pub(crate) struct Shared {
    pub(crate) project: Project,
    pub(crate) member: ProjectMember,
    /// False if the user was a member or invited already.
    pub(crate) changed: bool,
}

impl JsonOutput for Shared {}

/// `nudo project unshare`: the user that is no longer a member, and the project.
#[derive(Serialize)]
pub(crate) struct Unshared {
    pub(crate) project: Project,
    pub(crate) user: User,
}

impl JsonOutput for Unshared {}

/// `nudo project accept`: the project, and the keys by which the user's repos lead to it.
#[derive(Serialize)]
pub(crate) struct Joined {
    pub(crate) project: Project,
    pub(crate) keys: Vec<String>,
}

impl JsonOutput for Joined {}

/// `nudo project decline`: the invitation that was discarded.
#[derive(Serialize)]
pub(crate) struct Declined {
    pub(crate) invitation: ProjectInvitation,
}

impl JsonOutput for Declined {}

impl Ctx<'_> {
    pub(crate) fn project(&self, args: &ProjectArgs) -> Result<()> {
        self.client.require_api_version(API_VERSION_MEMBERS)?;
        match &args.action {
            ProjectAction::Invitations => return self.project_invitations(),
            ProjectAction::Accept { invitation, yes } => {
                return self.project_accept(invitation, *yes);
            }
            ProjectAction::Decline { invitation } => return self.project_decline(invitation),
            _ => {}
        }
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self.current_project()?,
        };
        match &args.action {
            ProjectAction::Share { user, role } => self.project_share(project, user, *role),
            ProjectAction::Unshare { user } => self.project_unshare(project, user),
            ProjectAction::Members => self.project_members(&project),
            ProjectAction::Invitations
            | ProjectAction::Accept { .. }
            | ProjectAction::Decline { .. } => unreachable!("answered above"),
        }
    }

    fn project_share(&self, project: Project, wanted: &str, role: ShareRole) -> Result<()> {
        let user = self.find_user(wanted)?;
        let existing = self.client.project_members(project.id)?;
        let changed = !existing.iter().any(|m| m.user_id == user.id);
        let role = match role {
            ShareRole::Editor => Role::Editor,
        };
        let member = self.client.add_project_member(
            project.id,
            &AddMember {
                user_id: user.id,
                role,
            },
        )?;
        // As it is now: `shared` was false before the first member.
        let project = Project {
            shared: project.shared || !member.pending,
            ..project
        };
        let out = Shared {
            project,
            member,
            changed,
        };
        self.emit(&out, || {
            let (project, user) = (
                self.style.bold(&project_name(&out.project)),
                escape_line(&out.member.name).into_owned(),
            );
            let role = role_name(out.member.role);
            match (out.changed, out.member.pending) {
                (true, true) => fl!(
                    "cli-project-invited",
                    project = project,
                    user = user,
                    role = role
                ),
                (false, true) => {
                    fl!(
                        "cli-project-already-invited",
                        project = project,
                        user = user
                    )
                }
                // A server that has no invitations.
                (true, false) => fl!(
                    "cli-project-shared",
                    project = project,
                    user = user,
                    role = role
                ),
                (false, false) => {
                    fl!("cli-project-already-shared", project = project, user = user)
                }
            }
        })
    }

    fn project_unshare(&self, project: Project, wanted: &str) -> Result<()> {
        let user = self.find_user(wanted)?;
        self.client.remove_project_member(project.id, user.id)?;
        let out = Unshared { project, user };
        self.emit(&out, || {
            fl!(
                "cli-project-unshared",
                project = self.style.bold(&project_name(&out.project)),
                user = escape_line(&out.user.name).into_owned()
            )
        })
    }

    fn project_members(&self, project: &Project) -> Result<()> {
        let members = self.client.project_members(project.id)?;
        self.emit(&members, || member_list(&members, &self.style))
    }

    fn project_invitations(&self) -> Result<()> {
        self.client
            .require_api_version(API_VERSION_PROJECT_INVITATIONS)?;
        let invitations = self.client.project_invitations()?;
        self.emit(&invitations, || {
            if invitations.is_empty() {
                fl!("cli-no-project-invitations")
            } else {
                invitation_list(&invitations, &self.style)
            }
        })
    }

    /// Sends the keys that were shown, so that one the project gets meanwhile is not accepted.
    fn project_accept(&self, wanted: &str, yes: bool) -> Result<()> {
        let invitation = self.find_invitation(wanted)?;
        if !yes && !self.confirm_invitation(&invitation)? {
            return Ok(());
        }
        let keys = invitation.keys;
        let project = self.client.accept_invitation(
            invitation.project_id,
            &AcceptInvitation { keys: keys.clone() },
        )?;
        let out = Joined { project, keys };
        self.emit(&out, || {
            let project = self.style.bold(&project_name(&out.project));
            let role = role_name(out.project.role);
            let shown = repo_keys(out.project.id, &out.keys);
            if shown.is_empty() {
                fl!(
                    "cli-project-joined-no-folder",
                    project = project,
                    role = role
                )
            } else {
                fl!(
                    "cli-project-joined",
                    project = project,
                    role = role,
                    keys = key_list(&shown)
                )
            }
        })
    }

    /// Asks whether to accept `invitation`, showing the repo keys that would use the
    /// project; an error when there is nobody to ask.
    fn confirm_invitation(&self, invitation: &ProjectInvitation) -> Result<bool> {
        let shown = repo_keys(invitation.project_id, &invitation.keys);
        let (project, listed) = (escape_line(&invitation.name), key_list(&shown));
        if self.json || !stdin().is_terminal() || !stdout().is_terminal() {
            let (message, hint) = if shown.is_empty() {
                (
                    fl!(
                        "cli-project-accept-unconfirmed-no-folder",
                        project = project.into_owned()
                    ),
                    fl!("cli-hint-accept-yes-no-folder"),
                )
            } else {
                (
                    fl!(
                        "cli-project-accept-unconfirmed",
                        project = project.into_owned(),
                        keys = listed
                    ),
                    fl!("cli-hint-accept-yes"),
                )
            };
            return Err(Error::Refused {
                code: "confirmation_required",
                message,
            }
            .with_hint(hint));
        }
        let project = self.style.bold(&project);
        let user = escape_line(&invitation.invited_by).into_owned();
        let question = if shown.is_empty() {
            fl!(
                "cli-project-accept-question-no-folder",
                project = project,
                user = user
            )
        } else {
            fl!(
                "cli-project-accept-question",
                project = project,
                user = user,
                keys = listed
            )
        };
        confirm(&mut stdin().lock(), &mut stderr(), &question)
    }

    fn project_decline(&self, wanted: &str) -> Result<()> {
        let invitation = self.find_invitation(wanted)?;
        self.client.decline_invitation(invitation.project_id)?;
        let out = Declined { invitation };
        self.emit(&out, || {
            fl!(
                "cli-project-declined",
                project = self.style.bold(&escape_line(&out.invitation.name))
            )
        })
    }

    /// The pending invitation the person means: the name of its project, ignoring case, or
    /// the end of its ID.
    fn find_invitation(&self, wanted: &str) -> Result<ProjectInvitation> {
        self.client
            .require_api_version(API_VERSION_PROJECT_INVITATIONS)?;
        let lower = wanted.trim().to_lowercase();
        let (by_name, others): (Vec<_>, Vec<_>) = self
            .client
            .project_invitations()?
            .into_iter()
            .partition(|i| i.name.to_lowercase() == lower);
        let mut found = by_name;
        if found.is_empty() && lower.len() >= MIN_ID_FRAGMENT {
            found = others;
            found.retain(|i| i.project_id.to_string().ends_with(&lower));
        }
        if found.len() > 1 {
            let ids: Vec<String> = found
                .iter()
                .map(|i| format!("{}  {}", i.project_id, escape_line(&i.invited_by)))
                .collect();
            return Err(Error::Refused {
                code: "ambiguous",
                message: fl!("cli-project-invitation-ambiguous", name = wanted),
            }
            .with_hint(fl!("cli-hint-use-id", ids = ids.join("\n  "))));
        }
        found.pop().ok_or_else(|| Error::Refused {
            code: "not_found",
            message: fl!("cli-project-invitation-not-found", name = wanted),
        })
    }

    /// The user the person means: a name, ignoring case, or the end of an ID as `nudo user
    /// ls` shows it.
    pub(super) fn find_user(&self, wanted: &str) -> Result<User> {
        let users = self.client.users()?;
        let lower = wanted.trim().to_lowercase();
        let by_name: Vec<&User> = users
            .iter()
            .filter(|u| u.name.to_lowercase() == lower)
            .collect();
        let found = if by_name.is_empty() && lower.len() >= MIN_ID_FRAGMENT {
            users
                .iter()
                .filter(|u| u.id.to_string().ends_with(&lower))
                .collect()
        } else {
            by_name
        };
        match found.as_slice() {
            [user] => Ok((*user).clone()),
            [] => Err(Error::Refused {
                code: "not_found",
                message: fl!("cli-user-not-found", name = wanted),
            }
            .with_hint(fl!("cli-hint-see-users"))),
            many => {
                let ids: Vec<String> = many
                    .iter()
                    .map(|u| format!("{}  {}", u.id, escape_line(&u.name)))
                    .collect();
                Err(Error::Refused {
                    code: "ambiguous",
                    message: fl!("cli-user-ambiguous", name = wanted),
                }
                .with_hint(fl!("cli-hint-use-id", ids = ids.join("\n  "))))
            }
        }
    }
}

/// What a role is called for a person.
fn role_name(role: Role) -> String {
    match role {
        Role::Owner => fl!("cli-role-owner"),
        Role::Editor => fl!("cli-role-editor"),
    }
}

/// The keys of `project` that a repo can have: without the one of a project with no folder,
/// which a server older than API 27 lists in the invitations to it.
fn repo_keys(project: ProjectId, keys: &[String]) -> Vec<&str> {
    keys.iter()
        .map(String::as_str)
        .filter(|key| !is_no_folder_key(project, key))
        .collect()
}

/// The keys of a project on one line.
fn key_list(keys: &[&str]) -> String {
    let keys: Vec<_> = keys.iter().map(|k| escape_line(k)).collect();
    keys.join(", ")
}

/// `nudo project invitations`: one line per project, with the end of its ID, its name, who
/// shares it and every key by which a repo would lead to it.
fn invitation_list(invitations: &[ProjectInvitation], style: &Style) -> String {
    invitations
        .iter()
        .map(|i| {
            let id = i.project_id.to_string();
            let project = style.bold(&escape_line(&i.name));
            let user = escape_line(&i.invited_by).into_owned();
            let keys = repo_keys(i.project_id, &i.keys);
            let text = if keys.is_empty() {
                fl!(
                    "cli-project-invitation-no-folder",
                    project = project,
                    user = user
                )
            } else {
                fl!(
                    "cli-project-invitation",
                    project = project,
                    user = user,
                    keys = key_list(&keys)
                )
            };
            format!("{}  {text}", style.dim(&id[id.len() - SHORT_ID_LEN..]))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `nudo project members`: one line per member, with the end of their ID, their name, their
/// role and the day they were added.
fn member_list(members: &[ProjectMember], style: &Style) -> String {
    let width = members
        .iter()
        .map(|m| display_width(&escape_line(&m.name)))
        .max()
        .unwrap_or(0);
    let roles: Vec<String> = members
        .iter()
        .map(|m| {
            if m.pending {
                fl!("cli-member-invited")
            } else {
                role_name(m.role)
            }
        })
        .collect();
    let role_width = roles.iter().map(|r| display_width(r)).max().unwrap_or(0);
    members
        .iter()
        .zip(&roles)
        .map(|(m, role)| {
            let id: Uuid = m.user_id;
            let id = id.to_string();
            format!(
                "{}  {}  {}  {}",
                style.dim(&id[id.len() - SHORT_ID_LEN..]),
                pad_to_width(&escape_line(&m.name), width),
                pad_to_width(role, role_width),
                style.dim(&when(m.added_at))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

//! `nudo project share|unshare|members`: who a project is shared with (ADR 2026-12-20, users
//! join an instance by invitation). The owner shares it with another user, who becomes an
//! editor of it, and removes them; a member can remove themself to leave.

use nudo_core::api::{API_VERSION_MEMBERS, AddMember, ProjectMember, User};
use nudo_core::model::{Project, Role, SHORT_ID_LEN};
use nudo_core::text::escape_line;
use serde::Serialize;
use uuid::Uuid;

use super::Ctx;
use super::devices::when;
use crate::cli::{ProjectAction, ProjectArgs, ShareRole};
use crate::error::{Error, Result};
use crate::i18n::project_name;
use crate::output::{JsonOutput, Style};
use crate::width::{display_width, pad_to_width};

/// The fewest characters of the end of an ID that name a user.
const MIN_ID_FRAGMENT: usize = 4;

/// `nudo project share`: the member that was added, and the project they were added to.
#[derive(Serialize)]
pub(crate) struct Shared {
    pub(crate) project: Project,
    pub(crate) member: ProjectMember,
    /// False if the user was a member already.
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

impl Ctx<'_> {
    pub(crate) fn project(&self, args: &ProjectArgs) -> Result<()> {
        self.client.require_api_version(API_VERSION_MEMBERS)?;
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self.current_project()?,
        };
        match &args.action {
            ProjectAction::Share { user, role } => self.project_share(project, user, *role),
            ProjectAction::Unshare { user } => self.project_unshare(project, user),
            ProjectAction::Members => self.project_members(&project),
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
        // As it is now: `shared` was false before the first share.
        let project = Project {
            shared: true,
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
            if out.changed {
                fl!(
                    "cli-project-shared",
                    project = project,
                    user = user,
                    role = role_name(out.member.role)
                )
            } else {
                fl!("cli-project-already-shared", project = project, user = user)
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

/// `nudo project members`: one line per member, with the end of their ID, their name, their
/// role and the day they were added.
fn member_list(members: &[ProjectMember], style: &Style) -> String {
    let width = members
        .iter()
        .map(|m| display_width(&escape_line(&m.name)))
        .max()
        .unwrap_or(0);
    let roles: Vec<String> = members.iter().map(|m| role_name(m.role)).collect();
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

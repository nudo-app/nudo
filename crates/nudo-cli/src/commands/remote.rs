//! `nudo remote add|rm|ls|find`: a task's links to issues and pull requests (ADR 0038).
//! They are read with their task, so `ls` asks for the task; `find` asks which tasks have an
//! item. There is no synchronisation: a link only records which item the task is about.

use std::io::{self, Write};

use nudo_core::Entity;
use nudo_core::api::{API_VERSION_LINK_NAMES, API_VERSION_SHARED_LINKS, AddLink};
use nudo_core::model::{LinkId, TaskLink, is_id_fragment};
use serde::Serialize;

use super::Ctx;
use crate::cli::{RemoteAction, RemoteArgs};
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};
use crate::output_links;

impl JsonOutput for TaskLink {}

/// `nudo remote rm`: the links unlinked, as they were named. An unlink answers with
/// nothing, and a failure carries the ones already unlinked as `detached`.
#[derive(Serialize)]
pub(crate) struct LinksDetached {
    pub(crate) detached: Vec<String>,
}

impl JsonOutput for LinksDetached {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

impl Ctx<'_> {
    pub(crate) fn remote(&self, args: &RemoteArgs) -> Result<()> {
        match &args.action {
            RemoteAction::Add {
                task,
                url,
                new_remote,
                service,
                name,
            } => self.remote_add(task, url, service.clone(), *new_remote, name.clone()),
            RemoteAction::Rm { task, links } => {
                self.remote_rm_to(&mut io::stdout().lock(), task, links)
            }
            RemoteAction::Ls { task } => {
                let links = self.client.task(task)?.links;
                self.emit(&links, || output_links::link_list(&links, &self.style))
            }
            RemoteAction::Find { url, service } => {
                self.client.require_api_version(API_VERSION_SHARED_LINKS)?;
                let tasks = self.client.tasks_for_url(url, service.as_deref())?;
                let stages = self.stage_names(&tasks)?;
                self.emit(&tasks, || {
                    if tasks.is_empty() {
                        return self.style.dim(&fl!("cli-remote-find-none"));
                    }
                    let lines: Vec<String> = tasks
                        .iter()
                        .map(|task| output::task_line(task, self.today, 0, &self.style, &stages))
                        .collect();
                    lines.join("\n")
                })
            }
        }
    }

    fn remote_add(
        &self,
        task: &str,
        url: &str,
        service: Option<String>,
        new_remote: bool,
        name: Option<String>,
    ) -> Result<()> {
        // A server below the level would ignore the name without a word.
        if name.is_some() {
            self.client.require_api_version(API_VERSION_LINK_NAMES)?;
        }
        // Asked for first, for its title, and so the link lands on the task found.
        let task = self.client.task(task)?;
        let body = AddLink {
            url: url.to_string(),
            service,
            new_remote,
            name,
        };
        let link = self.client.add_link(&task.id.to_string(), &body)?;
        // Another task may link the item too (ADR 0094): name them. A server below that
        // level cannot have shared it, and the note is not worth failing a link that was made.
        let others = if self.json
            || self
                .client
                .require_api_version(API_VERSION_SHARED_LINKS)
                .is_err()
        {
            Vec::new()
        } else {
            self.client
                .tasks_for_url(url, body.service.as_deref())
                .map(|tasks| tasks.into_iter().filter(|t| t.id != task.id).collect())
                .unwrap_or_default()
        };
        self.emit(&link, || {
            output_links::link_added(&link, &task, &others, &self.style)
        })
    }

    /// Unlinks the links named. Every reference is resolved against the task's links before
    /// any is unlinked, so a typo or an ambiguous fragment changes nothing; a link named
    /// twice, by whatever text, is unlinked once. Only a server failure midway leaves some
    /// of them unlinked, and the error carries those.
    fn remote_rm_to(&self, out: &mut impl Write, task: &str, references: &[String]) -> Result<()> {
        let task = self.client.task(task)?;
        let mut found: Vec<(&String, LinkId)> = Vec::new();
        for reference in references {
            let link =
                find_link(&task.links, reference).map_err(|err| link_error(err, reference))?;
            if !found.iter().any(|(_, id)| *id == link.id) {
                found.push((reference, link.id));
            }
        }
        let task = task.id.to_string();
        let mut detached: Vec<String> = Vec::new();
        for (reference, id) in found {
            if let Err(err) = self.client.detach_link(&task, &id.to_string()) {
                if !self.json && !detached.is_empty() {
                    let lines = || output_links::links_detached(&detached, &self.style);
                    let _ = self.emit_to(out, &detached, lines);
                }
                return Err(link_error(err, reference).with_detached_links(detached));
            }
            detached.push(reference.clone());
        }
        let detached = LinksDetached { detached };
        self.emit_to(out, &detached, || {
            output_links::links_detached(&detached.detached, &self.style)
        })
    }
}

/// The link among `links` that `reference` names, by the rule of the server: a full ID, or
/// a fragment that starts or ends the ID of exactly one.
fn find_link<'a>(links: &'a [TaskLink], reference: &str) -> Result<&'a TaskLink> {
    let fragment = reference.trim().to_lowercase();
    if let Ok(id) = fragment.parse::<LinkId>() {
        return links
            .iter()
            .find(|link| link.id == id)
            .ok_or_else(|| nudo_core::Error::not_found(Entity::Link, fragment).into());
    }
    if !is_id_fragment(&fragment) {
        return Err(nudo_core::Error::invalid_id(fragment).into());
    }
    let mut matches = links.iter().filter(|link| {
        let id = link.id.to_string();
        id.starts_with(&fragment) || id.ends_with(&fragment)
    });
    match (matches.next(), matches.next()) {
        (Some(link), None) => Ok(link),
        (None, _) => Err(nudo_core::Error::not_found(Entity::Link, fragment).into()),
        _ => Err(nudo_core::Error::ambiguous(Entity::Link, fragment).into()),
    }
}

/// `err`, from naming a link by `reference`, in words about links: the server's
/// `ambiguous` text of a server that predates `entity` speaks of tasks, as it does for every
/// ID fragment; one that reports the entity already says it right.
fn link_error(err: Error, reference: &str) -> Error {
    if err.code() != "ambiguous" || err.subject().is_some() {
        return err;
    }
    Error::Refused {
        code: "ambiguous",
        message: fl!(
            "error-ambiguous-link",
            prefix = reference.trim().to_lowercase()
        ),
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{LinkId, LinkKind, LinkState, TaskLink};

    use super::{find_link, link_error};
    use crate::error::Error;

    fn link(id: &str) -> TaskLink {
        TaskLink {
            id: id.parse::<LinkId>().unwrap(),
            source: "github:acme/app".into(),
            kind: LinkKind::Issue,
            remote_id: "1".into(),
            url: "https://github.com/acme/app/issues/1".into(),
            title: String::new(),
            state: LinkState::Open,
            name: String::new(),
        }
    }

    const FIRST: &str = "0193a000-0000-7000-8000-00000000aaaa";
    const SECOND: &str = "0193a000-0000-7000-8000-00000000bbbb";

    #[test]
    fn a_link_is_found_by_its_full_id_its_prefix_or_its_suffix() {
        let links = [link(FIRST), link(SECOND)];
        for reference in [
            FIRST,
            "0193a000-0000-7000-8000-00000000AAAA",
            " aaaa ",
            "00000000aaaa",
        ] {
            assert_eq!(find_link(&links, reference).unwrap().id, links[0].id);
        }
        assert_eq!(find_link(&links, "bbbb").unwrap().id, links[1].id);
    }

    #[test]
    fn a_fragment_of_two_links_is_ambiguous_and_of_none_not_found() {
        let links = [link(FIRST), link(SECOND)];
        for (reference, code) in [("0193a000", "ambiguous"), ("cccc", "not_found")] {
            let err = find_link(&links, reference).unwrap_err();
            assert_eq!(err.code(), code);
            assert_eq!(err.subject().unwrap().entity, "link");
        }
        let missing = "0193a000-0000-7000-8000-00000000cccc";
        assert_eq!(find_link(&links, missing).unwrap_err().code(), "not_found");
    }

    #[test]
    fn a_reference_that_is_not_an_id_is_invalid() {
        let links = [link(FIRST)];
        for reference in ["abc", "zzzz", ""] {
            assert_eq!(find_link(&links, reference).unwrap_err().code(), "invalid");
        }
    }

    #[test]
    fn an_ambiguous_link_is_named_a_link() {
        let api = |code: &str| Error::Api {
            code: code.into(),
            message: "prefix 'ab' matches more than one task".into(),
            subject: None,
            reason: None,
        };
        let err = link_error(api("ambiguous"), " AB ");
        assert_eq!(err.code(), "ambiguous");
        assert_eq!(err.to_string(), "prefix 'ab' matches more than one link");
        let other = link_error(api("not_found"), "ab");
        assert_eq!(other.to_string(), "prefix 'ab' matches more than one task");
    }

    #[test]
    fn a_server_that_names_the_entity_is_not_reworded() {
        let api = Error::Api {
            code: "ambiguous".into(),
            message: "prefix 'ab' matches more than one comment".into(),
            subject: Some(crate::error::Subject {
                entity: "comment".into(),
                reference: "ab".into(),
            }),
            reason: None,
        };
        let err = link_error(api, "AB");
        assert!(matches!(err, Error::Api { .. }), "{err:?}");
    }
}

//! `nudo remote add|rm|ls|find`: a task's links to issues and pull requests (ADR 0038).
//! They are read with their task, so `ls` asks for the task; `find` asks which task has an
//! item. There is no synchronisation: a link only records which item the task is about.

use std::io::{self, Write};

use nudo_core::api::AddLink;
use nudo_core::model::TaskLink;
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
            } => self.remote_add(task, url, service.clone(), *new_remote),
            RemoteAction::Rm { task, links } => {
                self.remote_rm_to(&mut io::stdout().lock(), task, links)
            }
            RemoteAction::Ls { task } => {
                let links = self.client.task(task)?.links;
                self.emit(&links, || output_links::link_list(&links, &self.style))
            }
            RemoteAction::Find { url, service } => {
                let task = self.client.task_for_url(url, service.as_deref())?;
                self.emit(&task, || {
                    output::task_line(&task, self.today, 0, &self.style)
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
    ) -> Result<()> {
        // Asked for first, for its title, and so the link lands on the task found.
        let task = self.client.task(task)?;
        let body = AddLink {
            url: url.to_string(),
            service,
            new_remote,
        };
        let link = self.client.add_link(&task.id.to_string(), &body)?;
        self.emit(&link, || {
            output_links::link_added(&link, &task, &self.style)
        })
    }

    /// Unlinks the links named, up to one that fails. A typo stops the command after the
    /// links named before it are gone, which a person sees.
    fn remote_rm_to(&self, out: &mut impl Write, task: &str, references: &[String]) -> Result<()> {
        let task = self.client.task(task)?.id.to_string();
        let mut detached: Vec<String> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for reference in references {
            // A link named twice, in another case, is unlinked once.
            let key = reference.trim().to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            if let Err(err) = self.client.detach_link(&task, reference) {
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
    use super::link_error;
    use crate::error::Error;

    #[test]
    fn an_ambiguous_link_is_named_a_link() {
        let api = |code: &str| Error::Api {
            code: code.into(),
            message: "prefix 'ab' matches more than one task".into(),
            subject: None,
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
        };
        let err = link_error(api, "AB");
        assert!(matches!(err, Error::Api { .. }), "{err:?}");
    }
}

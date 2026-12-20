//! What `nudo remote` and `nudo show` print about a task's links to issues and pull
//! requests (ADR 0038). User text is escaped field by field, like in [`crate::output`].

use nudo_core::model::{LinkKind, LinkState, Task, TaskLink};
use nudo_core::text::escape_line;

use crate::output::Style;

/// A link on one line: its short ID, what it is, its name if it has one, its URL, its state
/// if it is known and the remote title if there is one. In colour, the state is painted by
/// what it means: open in the success colour, merged in the accent one, closed in the
/// danger one and deleted dimmed.
pub fn link_line(link: &TaskLink, style: &Style) -> String {
    let kind = match link.kind {
        LinkKind::Issue => fl!("cli-link-kind-issue"),
        LinkKind::PullRequest => fl!("cli-link-kind-pull-request"),
        LinkKind::Link => fl!("cli-link-kind-link"),
        LinkKind::Unknown => String::new(),
    };
    let state = match link.state {
        LinkState::Open => style.success(&fl!("cli-link-state-open")),
        LinkState::Closed => style.danger(&fl!("cli-link-state-closed")),
        LinkState::Merged => style.accent(&fl!("cli-link-state-merged")),
        LinkState::Deleted => style.dim(&fl!("cli-link-state-deleted")),
        LinkState::Unknown => String::new(),
    };
    let mut parts = vec![
        style.dim(&link.short_id()),
        kind,
        escape_line(&link.name).into_owned(),
        escape_line(&link.url).into_owned(),
        state,
        escape_line(&link.title).into_owned(),
    ];
    parts.retain(|part| !part.is_empty());
    parts.join("  ")
}

/// `nudo remote ls`: one line per link, or a note that there are none.
pub fn link_list(links: &[TaskLink], style: &Style) -> String {
    if links.is_empty() {
        return style.dim(&fl!("cli-no-links"));
    }
    let lines: Vec<String> = links.iter().map(|l| link_line(l, style)).collect();
    lines.join("\n")
}

/// The links in `nudo show`, after the task's fields: a blank line, a heading and one
/// indented line each. Nothing when the task has no links.
pub fn detail_links(task: &Task, style: &Style) -> Vec<String> {
    if task.links.is_empty() {
        return Vec::new();
    }
    let mut out = vec![String::new(), style.bold(&fl!("cli-links-heading"))];
    out.extend(
        task.links
            .iter()
            .map(|l| format!("  {}", link_line(l, style))),
    );
    out
}

/// `nudo remote add`: the item linked and the task it was linked to, then the other tasks
/// that link the item, if any (ADR 0094).
pub fn link_added(link: &TaskLink, task: &Task, others: &[Task], style: &Style) -> String {
    let mut lines = vec![fl!(
        "cli-linked",
        task = style.dim(&task.short_id()),
        title = escape_line(&task.title).into_owned(),
        url = escape_line(&link.url).into_owned()
    )];
    if !others.is_empty() {
        lines.push(fl!("cli-linked-also"));
        lines.extend(others.iter().map(|other| {
            format!(
                "  {}  {}",
                style.dim(&other.short_id()),
                escape_line(&other.title)
            )
        }));
    }
    lines.join("\n")
}

/// `nudo remote rm`: one line per link unlinked, named as the user named it.
pub fn links_detached(detached: &[String], style: &Style) -> String {
    let lines: Vec<String> = detached
        .iter()
        .map(|id| style.confirm(&fl!("cli-link-detached", id = style.dim(&escape_line(id)))))
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use nudo_core::model::LinkId;
    use uuid::Uuid;

    use super::*;

    fn link(n: u128, state: LinkState, title: &str) -> TaskLink {
        TaskLink {
            id: LinkId::from_uuid(Uuid::from_u128(n)),
            source: "github:github.com/acme/app".into(),
            kind: LinkKind::PullRequest,
            remote_id: "7".into(),
            url: "https://github.com/acme/app/pull/7".into(),
            title: title.into(),
            state,
            name: String::new(),
        }
    }

    #[test]
    fn the_state_of_a_link_is_painted_by_what_it_means() {
        let style = Style::coloured();
        let open = link_line(&link(1, LinkState::Open, ""), &style);
        let closed = link_line(&link(1, LinkState::Closed, ""), &style);
        assert!(
            open.contains("m\x1b[0m") || open.contains("open\x1b[0m"),
            "{open:?}"
        );
        assert!(
            open.contains("m open\x1b[0m") || open.contains("mopen\x1b[0m"),
            "{open:?}"
        );
        assert!(closed.contains("mclosed\x1b[0m"), "{closed:?}");
        let colour = |line: &str, word: &str| {
            let end = line.find(word).unwrap();
            line[line[..end].rfind('\x1b').unwrap()..end].to_string()
        };
        assert_ne!(colour(&open, "open"), colour(&closed, "closed"));
        assert!(!link_line(&link(1, LinkState::Open, ""), &Style::plain()).contains('\x1b'));
    }

    #[test]
    fn a_web_link_is_named_a_web_page() {
        let mut web = link(0x00ab_c123, LinkState::Unknown, "");
        web.kind = LinkKind::Link;
        web.url = "https://acme.atlassian.net/browse/CB-6015".into();
        assert_eq!(
            link_line(&web, &Style::plain()),
            "abc123  web page  https://acme.atlassian.net/browse/CB-6015"
        );
    }

    #[test]
    fn a_link_shows_its_id_kind_and_url_then_what_is_known() {
        let style = Style::plain();
        let bare = link_line(&link(0x00ab_c123, LinkState::Unknown, ""), &style);
        assert_eq!(
            bare,
            "abc123  pull request  https://github.com/acme/app/pull/7"
        );
        let full = link_line(
            &link(0x00ab_c123, LinkState::Merged, "Fix\u{1b}[2J"),
            &style,
        );
        assert_eq!(
            full,
            "abc123  pull request  https://github.com/acme/app/pull/7  merged  Fix\\u{1b}[2J"
        );
    }

    #[test]
    fn a_named_link_shows_its_name_before_its_url() {
        let mut named = link(0x00ab_c123, LinkState::Unknown, "");
        named.name = "8536\u{1b}b".into();
        assert_eq!(
            link_line(&named, &Style::plain()),
            "abc123  pull request  8536\\u{1b}b  https://github.com/acme/app/pull/7"
        );
    }

    #[test]
    fn a_list_without_links_says_so() {
        let style = Style::plain();
        assert_eq!(link_list(&[], &style), "No links.");
        let two = [link(1, LinkState::Open, ""), link(2, LinkState::Closed, "")];
        assert_eq!(link_list(&two, &style).lines().count(), 2);
    }

    #[test]
    fn unlinked_links_are_named_as_the_user_named_them() {
        let detached = ["abc".to_string(), "d\u{7}".to_string()];
        assert_eq!(
            links_detached(&detached, &Style::plain()),
            "Unlinked abc\nUnlinked d\\u{7}"
        );
    }
}

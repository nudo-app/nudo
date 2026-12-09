# 0046. The detail shows remote links as short references

- Status: Accepted, amended by [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md) and [0104](0104-a-link-can-have-a-name-shown-instead-of-its-reference.md); amends [0038](0038-remote-links-named-by-the-forge.md) and [0039](0039-remote-links-registration-idempotence-and-wrapping.md)
- Date: 2026-11-16

## Context

[0038](0038-remote-links-named-by-the-forge.md) point 12 says the detail shows each remote link as "the remote's title, or the URL when the title is empty", and [0039](0039-remote-links-registration-idempotence-and-wrapping.md) point 3 lets that text wrap. In use (issue #592) the title repeats the task's own, is often in another language (tasks in Spanish, PRs in English), and a title or a whole URL takes several rows.

## Decision

1. **The detail shows the short reference, never the title** (amends 0038 point 12). The reference is `<marker>/<number>`, with the marker as the forge writes it: `issues/588`, `pulls/589`, `pull/12`, `merge_requests/3`, `pull-requests/4`. It comes from `nudo_core::remote::item_reference`, which shares the URL parsing of `parse_item_url`. When the URL names no item, the detail shows the URL.
2. **The state still follows** as ` · open`, in the dim style, or in yellow when it disagrees with the task's own state. The yellow marks only the state, so the reference always reads as a link.
3. **The reference is drawn in the theme's markdown `url` style** (accent and underlined, like bare URLs in notes) and stays an OSC 8 hyperlink that opens the URL. The state is not part of the hyperlink.
4. **With several links, each entry starts with a `• ` bullet** in the Markdown list marker style; with one, no bullet. The bullet is not part of the hyperlink. A reference wraps like any value (0039 point 3), but rarely needs to.

## Alternatives

- Keep the title: repeats the task's title and takes rows.
- The title with the reference: still takes rows, which is what the issue wants to avoid.

## Consequences

- A remote section of N links takes N rows.
- Two links to the same number in different repos look the same; the hyperlink still opens the right one.
- The title is still stored and sent; it is only not displayed in the detail.

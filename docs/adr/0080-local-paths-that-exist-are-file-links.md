# 0080. Local paths that exist are `file://` links

- Status: Accepted; amended by [0141](0141-what-the-tui-state-may-ask-the-system.md) §3
- Date: 2026-12-06

## Context

Notes and comments often name files (`src/main.rs:42`, `~/Projects/app/README.md`). The detail already draws URLs and the short ids of tasks as links, and opens `file:` addresses with the system's opener on a click ([0033](0033-tui-opens-web-links-on-a-plain-click.md)). A path in the text could be one too, but most words with a slash are not paths on this machine (`and/or`, a path on another machine, a file since removed): a link that leads nowhere is worse than none.

## Decision

1. **What reads as a path**: a word that starts with `/`, `~/`, `./` or `../`, or has a `/` after at least one character. An optional `:12` or `:12:3` after it is part of the link, not of the path. Trailing punctuation and opening brackets are not part of it. A word with no slash (`README.md`) is not one, nor is an address (`://`), and a path never overlaps a URL or a known short id.
2. **It is a link only if it exists on this machine.** A relative path is relative to the directory of the task's project here; a project with no directory on this machine links only absolute and `~` paths. Files and directories both count. Paths of other projects count too, if they exist.
3. **Where it is a link**: in text and in inline code, where it keeps the colour of the code and only gets the underline ([0079](0079-links-are-underlined-with-dots.md)); not in code blocks. It is an OSC 8 hyperlink to `file://` plus the resolved absolute path, with the characters a URL cannot hold percent-encoded, so `f`/`F`, `enter` and the click work as for any link, and it opens with the system's opener, not with `$EDITOR`.
4. **Over SSH paths are not links**: the files are on the server, not where the user is.
5. **Drawing never touches the disk.** `App::resolve_local_paths` looks for the paths written in the open task after each message and each reload, and keeps the answers; the view only reads them. A reload forgets them.

## Consequences

- A path that does not exist, or exists on another machine, stays plain text.
- A file made after its path was first looked for is found at the next reload (`r`), as the answers are kept until one.
- Opening a file at a line in the editor, paths in code blocks and Windows paths are left for other changes.

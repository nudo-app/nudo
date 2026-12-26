# The TUI asks before opening a file that can run

- Status: Accepted; amends [0032](0032-tui-links-as-osc-8-hyperlinks.md) (file links), [0033](0033-tui-opens-web-links-on-a-plain-click.md) §1 and §5, [0141](0141-what-the-tui-state-may-ask-the-system.md) §3
- Date: 2026-12-25

## Context

[0033](0033-tui-opens-web-links-on-a-plain-click.md) hands a `file:` link to the system's opener as it is written, and leaves a modified click to the terminal, which follows the OSC 8 hyperlink of [0032](0032-tui-links-as-osc-8-hyperlinks.md). Most files open in a viewer or an editor, but some start a program or an installer, and the text of a link does not say which. Members of a project are trusted with what they share, so asking about every file would only be in the way.

## Decision

1. **Ask only about what stands out.** Opening a `file:` link asks first when the file may run or install something, or when it is on another machine. Images, PDFs, video, audio, text, code without the execute permission and plain folders open directly. The rule is the same in every project, shared or not.
2. **What may run.** An extension that the system runs or installs on opening (a list per system, `runs` in `app/local_paths.rs`), a regular file with the execute permission unless its extension is that of an image, video, audio, document or text file, an alias of the Finder, and anything that is neither a regular file nor a folder. A folder asks only for its extension (`.app`). An address nudo cannot read, or a file it cannot examine, asks too.
3. **Another machine** is a `file:` address with a host other than `localhost`, or a path that starts with two separators. It is told from the address alone, without asking the disk. On Windows it is also a file that resolves to a network share.
4. **Judge and open the same thing.** A local path is resolved first; its target is what is judged, what the question shows (its end, if it does not fit) and what the opener is given. A file that is not there is not opened, and the footer says so.
5. **nudo opens `file:` links, modified click or not.** `file:` links are no longer sent to the terminal as OSC 8 hyperlinks, so that the terminal cannot open one without the question. This changes 0033 §5 for `file:` links only; web and mail links keep it.
6. **The disk exception of 0141** covers this too: `app/local_paths.rs` examines the file of a link on the main thread, when it is opened, and reads its first bytes to tell an alias.

Over SSH nothing changes: the address is copied, without a question.

## Consequences

- Opening a program from a note takes one more key.
- A terminal that recognises paths or addresses on screen by itself may still open them.
- Examining a file on a disk that does not answer, such as a network mount that is down, holds the TUI until it does.
- Without its hyperlink, a `file:` link cannot be opened with the terminal's own click, nor over SSH with it; a click copies the address there.
- The lists of extensions are kept by hand. What an application does with any other kind of file is the user's association, which nudo does not read.
- There is no setting to turn the question off, and the mobile app is unchanged.

## Alternatives considered

- Asking before every file: most files are pictures and documents that members of the project are trusted to share, and a question that is always there is answered without reading it.
- Copying `file:` addresses instead of opening them: rejected in 0033, and still rejected.
- Keeping the OSC 8 hyperlink: the terminal would open the file without the question.
- Judging by the extension alone: a program without an extension runs when opened on macOS.

# 0102. Terminal.app keeps the plain underline

- Status: Accepted; amends [0079](0079-links-are-underlined-with-dots.md)
- Date: 2026-12-09

## Context

[0079](0079-links-are-underlined-with-dots.md) dots the underline of links with `CSI 4:4 m` and assumes that a terminal that does not know the styles keeps the plain line. Apple's Terminal.app does not: it does not understand the `:` subparameter and reads the sequence as SGR 44, a blue background, so every link shows on blue.

## Decision

1. **The dotted underline is only sent to terminals that are not known to misread it.** `hyperlink::knows_underline_styles` is an exclusion list over the environment, like `opener::over_ssh`: it is false only with `TERM_PROGRAM=Apple_Terminal`. Ghostty, kitty, WezTerm, iTerm2 and any other terminal keep the dots.
2. **It is read once, at startup**, into a field of `Tty`; `draw` calls `dot_underlines` only when it is set. Where it is not, the plain `SGR 4` that ratatui already emits stays.

## Consequences

- Terminal.app shows links with a plain underline and no background.
- Terminal.app seen through ssh or tmux is not detected, as `TERM_PROGRAM` does not get there; it still shows the blue background.
- A new terminal that misreads the sequence is one more entry of the list.

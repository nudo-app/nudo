# 0077. A highlighted comment has a faint background, and its byline is a plain line

- Status: Accepted; amends [0030](0030-task-comments.md), [0045](0045-the-tui-colours-come-from-an-embedded-theme.md) and [0061](0061-a-highlighted-comment-is-marked-by-a-thin-bar.md); point 8 amended by [0096](0096-the-detail-shows-the-comments-oldest-first.md)
- Date: 2026-12-06

## Context

[0061](0061-a-highlighted-comment-is-marked-by-a-thin-bar.md) marked the highlighted comment with a thin `▏` bar and put each byline on a band (the `comment_header` surface), because a background over a long body was hard to read and two comments were split only by a blank line. Seen in use, the bar was easy to miss, the band took three rows for one line of text, the margin column pushed every comment off the column of the notes, and the buttons spelled out `edit  delete` in each language.

## Decision

1. **The highlighted comment has a faint background.** The detail paints it over every row of the comment, padding included, and over one cell of the detail's margin on each side (the right one only when it is blank). A cell that already has a background keeps it. The bar is gone.
2. **A new surface, `comment_selected`**, gives that background: `amount = 0.04`; without a surface, `fallback` `#2c3038` in dark and `#e8ebf0` in light, or `fallback_256` 237 and 254: a shade the eye still tells from the background, as 235 and 255 were not. It is the faintest of the surfaces: it lies under the whole text of a comment, and the rule of 0.06 between the surfaces of a row does not apply to it. `Theme::comment_selected` reads it.
3. **A comment has a line of padding above and below.** They are layout, tagged with the comment so that the background covers them, and they are what splits two comments: the blank line between them is gone. The padding above the first comment is the gap under the tab of the comments, so the tab's own blank line is dropped when there are comments.
4. **The byline is a plain line**: the author in bold in a colour of its own, ` · date and time` dim, and the buttons at the right end in the accent colour. The colour comes from a hash (FNV-1a) of the trimmed name over a palette of six soft colours, so an author always has the same one; a light terminal gets a second palette of the same hues, deeper, each at least 4.5:1 against white (the soft ones are about 2:1), at the same index, chosen by `Theme::is_light`. Without 24-bit colour it maps to the nearest of the 256 (`Theme::rgb_color`, which `label_pill` uses too). Too narrow for the whole author beside the date and the buttons, the author takes a line of its own (cut with an ellipsis only if it is longer than the line) and the date and the buttons go on the next, so the name is never the part that is lost. Under the byline, a dashed rule `╌` in the `separator` colour across the width (layout, so it is not copied); then the body.
5. **The comments align with the notes**: the byline, the rule and the body start at the column of the notes' text, with no margin.
6. **The buttons are icons.** With `tui.icons`, a pencil (`nf-fa-pencil`) and a trash can (`nf-fa-trash_o`), each followed by a space as the other icons are; without it, `✎` and `✕`. Two columns between them, at the right end of the line, and dropped when the whole date does not fit beside them, as in 0061. The `tui-comment-edit` and `tui-comment-delete` texts leave the catalogs.
7. **`comment_header` leaves the theme.** It is removed from the embedded themes, the skill's copy and the `Styles`. The theme format still accepts `[surfaces.comment_header]` and ignores it, so a theme that sets it keeps loading, as with `on_alert` in [0075](0075-pill-text-is-black-or-white-by-apca.md). `comment_selected` is added to the list of surfaces in 0045, point 5.
8. **The detail shows the comments newest first** (amendment). The newest sits right under the tab, the `↓` and `↑` keys go through them in that order, and a comment just added is highlighted and brought into sight at the top, instead of the detail scrolling to its end. A comment that comes in from elsewhere while the reader is scrolled into the comments, below their tab, does not move what is on screen: the detail remembers which comment was at the top of the screen and the line it was on (`CommentAnchor`, in the open task's state (`app/detail.rs`)), and when that comment moves in the next frame (up or down: a comment deleted above it, the notes shrinking) and the scroll is still the one it was taken at, the scroll moves with it. With the tab or the text above it in sight nothing is compensated and the new comment shows at the top of the comments; nor is it for a comment added from this session, which is highlighted and brought into sight. The order of a task's `comments` in the API, the database and `nudo` stays oldest first ([0030](0030-task-comments.md)): only the TUI reverses it.
9. **The `+ comment` button that closes the comments sits on a rule** (amendment): a line like the tab's, without the tab, across the detail, with the button near its right end as in the tab. Point 5 of 0061 is amended: it was a bare button at the right.
10. **Only one `+ comment` button is in sight at a time** (amendment): while the tab's shows, the one that closes the comments is not drawn (its line stays, blank, so nothing moves when scrolling) and cannot be clicked; it shows once the tab has scrolled away, for a long list of comments.

This replaces points 1 and 2 of 0061 (the bar, the band) and its point 3 (the dashed rule between two comments: the padding splits them now). Points 4 to 6 of 0061, the behaviour of the buttons, stand; only how the first two look changes (point 6 above).

## Alternatives

- **Keep the bar and add the background.** Two marks for one thing; the background alone is enough once the padding gives it room.
- **One author colour from the theme.** A theme would have to name several colours and each would have to read on any background; a fixed soft palette is picked once, and `mono` is left alone (its test only checks the colours of the theme, not those the view derives).
- **Keep the translated words for the buttons.** They need width the icons do not, and one glyph each is the same in every language.

## Consequences

- The theme has `comment_selected` and no `comment_header`; a user theme that set the latter still loads. A standalone user theme (one with no `extends`) written before must add `[surfaces.comment_selected]`, or extend the default, like earlier surfaces: without it the theme does not load and the error names the missing key.
- A comment is two rows of padding, the byline and the rule, where it was two rows of band, the byline, an empty line and the rule between comments.
- In `mono`, the author colours are not grays: the palette is not part of the theme.

# 0061. A highlighted comment is marked by a thin bar, its byline sits on a band, and the comments have mouse buttons

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md); amended by [0070](0070-layout-rows-are-not-copied.md) and [0077](0077-a-highlighted-comment-has-a-faint-background.md)
- Date: 2026-11-27

## Context

A highlighted comment looked like a highlighted subtask: the selection bar, a background and bold text over every line of it. A comment is long and the subtask is a row, so the background washed over the text, and when scrolling long comments it was hard to tell where one started and ended: the byline was dim, and only an empty line split two comments. Comments could be added, edited and deleted only with the keyboard (`C`, `e`, `del`).

## Decision

1. **The highlighted comment is marked by a thin bar only.** A `▏` in the accent colour takes the margin's cell on every line of the comment (byline, empty line and body), with no background, no bold and no padding. Subtasks keep the selection bar and background.
2. **The byline sits on a band.** A new theme surface, `comment_header`, gives the band's background and its readable text (through the same code as the pills: a shade off the terminal's background under the palette's `text`, or fixed colours without one). The author is bold, the date is not dim. The margin stays outside the band, so the bar shows on the byline too. The surface is added to the list in [0045](0045-the-tui-colours-come-from-an-embedded-theme.md), point 5, and is grey in the `mono` theme like the others.
3. **A dashed rule splits two comments**, in both densities, in place of the empty line that was there, so no comment gets longer. It is the rule between subtasks and tasks (`view/panel.rs`).
4. **Edit and delete are buttons at the right end of the byline.** A click on `edit` does what `e` does (the input, or the editor when the comment spans lines) and one on `delete` what `del` does (it asks first); both highlight the comment. They are laid out after the author, which is cut first; when the whole date does not fit beside them they are not drawn. A click on a button never starts a text selection.
5. **A `+ comment` button closes the comments**, below the last one, right-aligned. It opens the same input as the one in the header and as `C`. It is not drawn when there are no comments (the header's is right there) or when it does not fit.
6. **The `+ comment` button in the header is a stop of the keys.** `↓` from the last dependency or subtask goes to it, and `↓` from it to the first comment; `↑` goes the other way; `enter` on it opens the input. A stop that is not on screen is skipped as a comment off screen is. Edit, delete and the bottom button are for the mouse only.

Out of scope: hover; navigating edit, delete or the bottom button with the keys; leaving the button labels out of a copied byline.

## Alternatives

- **Keep the background on the highlighted comment and add the header band.** Two surfaces on the same lines hide each other, and the long highlighted body is what hurt to read.
- **Reuse `selection` for the band.** It would be taken for the highlighted subtask.
- **Show the dashed rule only in the comfortable density.** Comments are already always separated, so the rule replaces the empty line at no cost to the line count.

## Consequences

- The theme has one more surface, `comment_header`; themes that do not set it get the default.
- `FrameMap::comment_button` becomes `FrameMap::detail_buttons`, a list of `(Rect, DetailButton)` like the header's buttons.
- `DetailItem` has a new case, `CommentButton`.

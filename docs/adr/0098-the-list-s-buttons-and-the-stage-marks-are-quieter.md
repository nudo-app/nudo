# 0098. The list's buttons and the stage marks are quieter

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) and [0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md); amended by [0108](0108-the-factory-view-switches-with-f-and-links-are-chosen-with-brackets.md); amended by [0172](0172-the-factory-button-is-in-the-link-colour-while-the-view-is-on.md)
- Date: 2026-12-08

## Context

Used for a day, the factory view of [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) showed some rough edges. Its `⚒` button is drawn much smaller than the Nerd Font icons beside it, and it is the only symbol among the written buttons when icons are off. Seven headers in seven colors read as noise. Without icons, the stage mark of [0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md), `⚙`, is the same gear as the dashboard button. In a narrow list the written buttons did not fit and the first ones went away.

## Decision

1. **The factory button.** With icons it is `nf-fa-industry` (U+F275), the same family as the tag and the magnifying glass. Without icons it is written, like the other buttons, from the catalog (`tui-header-factory-button`).
2. **Written buttons are boxes.** Without icons each list button is its name with a blank at each side, on the selection background, instead of between brackets. The factory button keeps the warning color while the view is on.
3. **Short form.** When the names do not all fit, every button shows its key instead (`v`, `c`, `l`, `s`), in the same box. Only if those do not fit either do buttons go, from the first.
4. **Centered.** The buttons are centered on the list's top edge, never over the `«` at its start nor closer than three `─` to the maximize button at its end.
5. **Neutral stage headers.** In the factory view every stage header takes `Theme::soft_text`; the stage's color stays on the task's mark and pill.
6. **The stage mark without icons is `ϟ`** (U+03DF), a bolt like the one with icons; the gear is only the dashboard's.
7. **The dashboard's gear is always in the header** of a project's view, also with the list off screen (the sidebar alone, or a task over the whole width).

## Consequences

- The written buttons take two more columns each than with brackets, so the short form shows up sooner in narrow lists.
- A user with icons off learns the keys from the short form.

## Alternatives considered

- **Color emoji (`🏭 🔖 🔍`).** Wide everywhere, but they ignore the theme and cannot show the factory view as on by color.
- **`↯` or `→` as the stage mark.** `ϟ` read best next to the stage names.

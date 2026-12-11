# 0125. The sidebar searches its projects, and `g` goes

- Status: Accepted; amends [0052](0052-m-moves-a-task-under-another-task-or-to-another-project.md) and [0086](0086-popups-and-the-search-take-the-mouse.md)
- Date: 2026-12-11

## Context

`g` opened a popup that picked a project by typing part of its name. It duplicated the sidebar's list and covered it. From anywhere in the app the sidebar is one or two presses of `←` or `h` away, so what the popup added was only the search.

## Decision

1. **`s` and `/` with the focus on the sidebar open a search at the top of the sidebar**, above the logo, in place of the task search. With any other focus, or with the sidebar hidden (`b`), they open the header's task search as before. It also opens in the factory view, as it searches no task. It is a `Modal::SidebarSearch` with a `TextInput`, not one more `InputKind`: the footer, the prompt, the submit and the drafts have nothing to do with it.
2. **The field is drawn as the header's search**: `/text` in the warning colour, the cursor at the caret, a faint word (`tui-hint-search-projects`) while it is empty, and the part around the cursor with a `…` when it does not fit. The drawing moves out of `header_filter` to `view/search_field.rs`, which both use. It has no `✕`, and it always starts empty.
3. **What it lists.** With no text, the usual list. With text, only the inbox and the projects whose name matches, word by word, ignoring case and accents (`rank_words`, the rule `g` and the label picker use), ordered by rank and, among equals, by the sidebar's order. Today, Upcoming and All are hidden and no separator groups the matches. With no match, the line "No match".
4. **The search has a highlight of its own.** Typing and the arrows move it among the matches and leave the list's view alone, so that no key reloads, closes the open task or changes the panel. It starts on the current view; every change of the text sends it to the first match and scrolls the sidebar to its top. `enter` opens the highlighted view and moves the focus to the list, as `enter` in the sidebar does (with no match, it does nothing); `esc` closes the search, leaves the view and the focus where they were and brings the current view back into sight.
5. **The mouse is as in the header search (0086).** It is captured while the search is open. A press closes it as `esc` does and then acts as if it were not open, so a press on a project of the filtered list opens that project; a press on the field's row leaves it open; the wheel scrolls the sidebar and leaves it open.
6. **`g` goes**: its key and its help entry, `Purpose::Goto` of the picker, its catalog texts and its tests. It is left with no action.

## Consequences

- One place lists and searches the projects, and it shows them where they already are.
- With the sidebar hidden there is no search of projects: `b` brings the sidebar back, and `s` searches there.
- `Modal::typed_in_place` names the searches that leave the panels to the mouse, in the header or the sidebar.

## Alternatives considered

- **Change the view live while typing.** Every key would change the panel, close the open task and send a `Reload` with `c` on "all".
- **One more `InputKind`.** It would have to be excluded from the footer, `prompt`, `submit` and the drafts.
- **Keep Today, Upcoming and All in the filter.** The aim is to find a project; `g` did not offer them either.
- **Order the matches as the sidebar does.** The best match first is what `g` did, and it makes `enter` on the first open the best.

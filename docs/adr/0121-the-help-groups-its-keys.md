# 0121. The help groups its keys

- Status: Accepted
- Date: 2026-12-11

## Context

The help listed every key in one column of 38 rows, in the order of the key table, with the keys on the left and the descriptions after them. Related keys were apart, and a description wrapped onto two rows read as two entries.

## Decision

1. **The keys go in groups**, each under its title in the dim colour, with a blank row between groups: Navigation, Views, Tasks, Notes and comments, Labels and search, Screen and General. `keymap::HELP` lists the groups and their actions in order, apart from the key table, whose order no longer matters to the help; `keymap::help_groups` gives them with their texts.
2. **Each row is a bullet, the description and, at the right end of its first line, the keys.** The description wraps short of the row's own keys and under itself, and one blank column is left before the scrollbar.
3. **In the keys, `|` separates keys that do the same and `/` the keys of opposite actions**, in the order the description says them (`del | bksp`, `j / k`). The separators are in the dim colour and the keys in the accent one.
4. **The help is 80 columns wide**, as far as the screen allows; the other popups stay 60 wide (`Panel::render_in` takes the width).
5. **The descriptions start with a capital letter**, and `↑ ↓ ← → | enter` is one row, «Move between tasks and panels».

## Consequences

- The help is 52 rows instead of 38 and scrolls on more screens.
- A new key action is added to a group of `HELP` as well as to the key table (UC1).

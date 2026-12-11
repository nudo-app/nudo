# 0128. The factory view shows only where there is a factory

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)
- Date: 2026-12-11

## Context

[0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) made the factory view a global toggle with its button always drawn. In a project with no factory (only the mandatory stages `open` and `needs-input`) the button led to a view with nothing to group, and a notice under the list said how to set one up.

## Decision

1. **Having a factory** is what `Project::has_factory()` says: some stage besides the mandatory ones. A server of level < 12 sends no stages and counts as having one, as before. A view has a factory when some of its visible projects has one: Today, Upcoming and All if any project does, the inbox never. Data not loaded yet counts as none.
2. **A preference and an effective view.** `f` and `tui.json` keep a global preference (`ListView::factory_wanted`). The view that shows is derived: the preference and the view having a factory (`ListView::factory`). Switching to a project without a factory shows its tasks and leaves the preference alone; coming back to one with a factory brings the factory view back. Setting up or removing a factory with the view open switches it as soon as the reload arrives. Only the preference is saved to `tui.json`, so quitting in a project without a factory forgets nothing. Automatic changes say nothing on the status line.
3. **No button without a factory.** The factory button on the list's top border is not drawn in a view without one, and the completed and search buttons are those of the usual view.
4. **`f` without a factory** changes nothing and puts on the status line how to set one up: `tui-factory-hint` in a project, `tui-factory-hint-all` in Today, Upcoming and All, which have no Factory tab to point at.
5. **The notice under the list goes away**, as the factory view cannot open in a project without a factory.
6. **The search ends** if the factory view turns on by itself (on entering a project with a factory or on setting one up), as [0107](0107-the-factory-view-has-no-search.md) wants no search there.

## Consequences

- 0097 section 1 (the button common to every view and project) and section 7 (what is remembered: the preference, not the view that shows) are amended.
- The `bool` of the button becomes an `Option<bool>` (`None`: no button).

## Alternatives considered

- Turning the preference off on entering a project without a factory: the view would be lost on coming back.
- Remembering the view per project in `tui.json`: more state that nobody asked for.
- Leaving `f` silent without a factory: the user would not know why nothing happens.

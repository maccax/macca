---
name: SetPauseMenuDisabled
kind: function
category: HUD
status: stable
confidence: verified
---

# SetPauseMenuDisabled

Keeps the player from opening the pause menu of the game, without a loop, until you give it back or your resource stops.

```lua
SetPauseMenuDisabled(disabled: boolean): void
```

## Parameters

- `disabled` (boolean): true keeps the menu closed, false gives it back.

## Returns

No return value.

## Notes

Client only. A menu that is already open closes as usual. Several resources can ask: the menu comes back when none does. Checked in game on 19/12/2026 with the Esc key: IsControlJustPressed still reads it, so a resource can open its own menu.

## Example

```lua
SetPauseMenuDisabled(true) -- the race starts
-- ...
SetPauseMenuDisabled(false) -- the race is over
```

See also: DisableFrontendThisFrame, IsPauseMenuActive

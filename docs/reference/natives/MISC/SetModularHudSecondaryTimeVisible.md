---
name: SetModularHudSecondaryTimeVisible
kind: native
category: MISC
status: stable
confidence: verified
---

# SetModularHudSecondaryTimeVisible

Shows or hides the secondary time on the modular HUD.

```lua
SetModularHudSecondaryTimeVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): True to show, false to hide.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudSecondaryTimeVisible(true)
```

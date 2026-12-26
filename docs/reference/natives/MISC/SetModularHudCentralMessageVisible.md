---
name: SetModularHudCentralMessageVisible
kind: native
category: MISC
status: stable
confidence: verified
---

# SetModularHudCentralMessageVisible

Sets the visibility of the central message on the modular HUD.

```lua
SetModularHudCentralMessageVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): True to show, false to hide.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudCentralMessageVisible(true)
```

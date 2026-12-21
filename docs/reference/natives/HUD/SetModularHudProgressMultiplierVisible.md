---
name: SetModularHudProgressMultiplierVisible
kind: native
category: HUD
status: stable
confidence: verified
---

# SetModularHudProgressMultiplierVisible

Shows or hides the progress meter multiplier.

```lua
SetModularHudProgressMultiplierVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): True to show, false to hide.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudProgressMultiplierVisible(true)
```

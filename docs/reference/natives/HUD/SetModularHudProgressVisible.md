---
name: SetModularHudProgressVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudProgressVisible

Shows or hides the pink progress bar at the top centre.

```lua
SetModularHudProgressVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudProgressVisible(true)
```

See also: SetModularHudProgress, StartModularHudScript

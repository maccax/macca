---
name: SetModularHudProgress
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudProgress

Sets the pink progress bar at the top centre.

```lua
SetModularHudProgress(value: number): void
```

## Parameters

- `value` (number): From 0 (empty) to 1 (full).

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudProgress(0.5)
SetModularHudProgressVisible(true)
```

See also: SetModularHudProgressVisible

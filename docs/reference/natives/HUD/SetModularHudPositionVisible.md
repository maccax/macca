---
name: SetModularHudPositionVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPositionVisible

Shows or hides the race position, on a checkered flag with a pink line.

```lua
SetModularHudPositionVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPositionVisible(true)
```

See also: SetModularHudPositionCurrent, StartModularHudScript

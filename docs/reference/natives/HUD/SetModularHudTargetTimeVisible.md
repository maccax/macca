---
name: SetModularHudTargetTimeVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudTargetTimeVisible

Shows or hides the time to beat.

```lua
SetModularHudTargetTimeVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudTargetTimeVisible(true)
```

See also: SetModularHudTargetTime, StartModularHudScript

---
name: SetModularHudCentralTimeVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudCentralTimeVisible

Shows or hides the timer at the top centre.

```lua
SetModularHudCentralTimeVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudCentralTimeVisible(true)
```

See also: SetModularHudCentralTime, StartModularHudScript

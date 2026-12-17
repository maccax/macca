---
name: SetModularHudPrimaryTimeVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPrimaryTimeVisible

Shows or hides the main timer, at the bottom right.

```lua
SetModularHudPrimaryTimeVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPrimaryTimeVisible(true)
```

See also: SetModularHudPrimaryTime, StartModularHudScript

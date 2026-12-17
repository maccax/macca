---
name: SetModularHudCentralTime
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudCentralTime

Sets the timer at the top centre ("01:01.000").

```lua
SetModularHudCentralTime(ms: integer): void
```

## Parameters

- `ms` (integer): The time shown, in milliseconds.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudCentralTime(61000)
SetModularHudCentralTimeVisible(true)
```

See also: SetModularHudCentralTimeVisible

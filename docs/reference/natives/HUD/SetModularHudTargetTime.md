---
name: SetModularHudTargetTime
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudTargetTime

Sets the time to beat, in its frame under the main timer.

```lua
SetModularHudTargetTime(ms: integer): void
```

## Parameters

- `ms` (integer): The time to beat, in milliseconds.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudTargetTime(90000)
SetModularHudTargetTimeVisible(true)
```

See also: SetModularHudTargetTimeVisible, SetModularHudTargetText

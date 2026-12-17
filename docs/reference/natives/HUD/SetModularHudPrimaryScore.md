---
name: SetModularHudPrimaryScore
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPrimaryScore

Sets the large number under the main timer.

```lua
SetModularHudPrimaryScore(score: integer): void
```

## Parameters

- `score` (integer): The number shown.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPrimaryScore(3)
SetModularHudPrimaryScoreVisible(true)
```

See also: SetModularHudPrimaryScoreVisible

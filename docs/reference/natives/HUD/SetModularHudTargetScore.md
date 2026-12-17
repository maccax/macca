---
name: SetModularHudTargetScore
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudTargetScore

Sets the target score: a small frame with the number and a green dot, under the main score.

```lua
SetModularHudTargetScore(score: integer): void
```

## Parameters

- `score` (integer): The number shown.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudTargetScore(4)
SetModularHudTargetScoreVisible(true)
```

See also: SetModularHudTargetScoreVisible

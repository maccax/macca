---
name: SetModularHudTargetScoreVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudTargetScoreVisible

Shows or hides the target score.

```lua
SetModularHudTargetScoreVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudTargetScoreVisible(true)
```

See also: SetModularHudTargetScore, StartModularHudScript

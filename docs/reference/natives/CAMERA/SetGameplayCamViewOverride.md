---
name: SetGameplayCamViewOverride
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# SetGameplayCamViewOverride

Overrides the gameplay camera view check until the override is cleared.

```lua
SetGameplayCamViewOverride(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): Forced result of the view check.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetGameplayCamViewOverride(true)
```

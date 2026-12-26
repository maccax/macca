---
name: SetGameplayCamViewOverride
kind: native
category: CAMERA
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGameplayCamViewOverride(true)
```

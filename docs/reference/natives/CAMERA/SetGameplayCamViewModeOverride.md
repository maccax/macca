---
name: SetGameplayCamViewModeOverride
kind: native
category: CAMERA
status: stable
confidence: strong
---

# SetGameplayCamViewModeOverride

Overrides the gameplay camera view mode.

```lua
SetGameplayCamViewModeOverride(mode: uint32): void
```

## Parameters

- `mode` (uint32): View mode from 0 to 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGameplayCamViewModeOverride(0)
```

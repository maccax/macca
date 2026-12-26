---
name: SetGameplayCamViewModeOverride
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# SetGameplayCamViewModeOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides the gameplay camera view mode.

```lua
SetGameplayCamViewModeOverride(mode: uint32): void
```

## Parameters

- `mode` (uint32): View mode from 0 to 2.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: view mode from 0 to 2
SetGameplayCamViewModeOverride(mode)
```

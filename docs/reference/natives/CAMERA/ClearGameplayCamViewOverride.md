---
name: ClearGameplayCamViewOverride
kind: native
category: CAMERA
status: stable
confidence: verified
---

# ClearGameplayCamViewOverride

Restores the normal gameplay camera view check.

```lua
ClearGameplayCamViewOverride(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearGameplayCamViewOverride()
```

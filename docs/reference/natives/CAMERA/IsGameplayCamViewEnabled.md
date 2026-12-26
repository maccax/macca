---
name: IsGameplayCamViewEnabled
kind: native
category: CAMERA
status: stable
confidence: verified
---

# IsGameplayCamViewEnabled

Reads the gameplay camera view state including any active override.

```lua
IsGameplayCamViewEnabled(): boolean
```

## Returns

True if the gameplay camera view is enabled after any override.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsGameplayCamViewEnabled())
```

---
name: IsGameplayCamViewEnabled
kind: native
category: CAMERA
status: experimental
confidence: verified
---

# IsGameplayCamViewEnabled

Reads the gameplay camera view state including any active override.

```lua
IsGameplayCamViewEnabled(): boolean
```

## Returns

Reads the gameplay camera view state including any active override.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsGameplayCamViewEnabled())
```

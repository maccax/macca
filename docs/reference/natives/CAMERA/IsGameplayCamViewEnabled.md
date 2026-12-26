---
name: IsGameplayCamViewEnabled
kind: native
category: CAMERA
status: experimental
confidence: verified
---

# IsGameplayCamViewEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

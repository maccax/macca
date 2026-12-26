---
name: IsTeleportPlayerSwitchStageReady
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsTeleportPlayerSwitchStageReady

Checks whether the later stage of a change of character by teleportation is ready.

```lua
IsTeleportPlayerSwitchStageReady(): boolean
```

## Returns

true when that stage is ready, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsTeleportPlayerSwitchStageReady())
```

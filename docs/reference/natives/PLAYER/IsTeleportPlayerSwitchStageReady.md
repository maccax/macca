---
name: IsTeleportPlayerSwitchStageReady
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsTeleportPlayerSwitchStageReady

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

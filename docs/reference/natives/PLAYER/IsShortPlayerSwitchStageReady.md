---
name: IsShortPlayerSwitchStageReady
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsShortPlayerSwitchStageReady

Checks whether a stage of a short change of character is ready.

```lua
IsShortPlayerSwitchStageReady(): boolean
```

## Returns

true when that stage is ready, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsShortPlayerSwitchStageReady())
```

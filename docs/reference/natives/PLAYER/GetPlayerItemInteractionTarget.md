---
name: GetPlayerItemInteractionTarget
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerItemInteractionTarget

Looks up a target during selected item interactions. Also check that the returned entity is valid.

```lua
GetPlayerItemInteractionTarget(player: uint32): (boolean, Entity)
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

- `result` (boolean): Looks up a target during selected item interactions. Also check that the returned entity is valid.
- `interactionTargetOut` (Entity): Sixteen-byte entity reference to validate after success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local found, target = GetPlayerItemInteractionTarget(PlayerId())
if found and DoesEntityExist(target) then print(GetEntityModel(target)) end
```

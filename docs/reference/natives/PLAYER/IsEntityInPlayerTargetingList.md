---
name: IsEntityInPlayerTargetingList
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsEntityInPlayerTargetingList

Checks whether an entity belongs to a player targeting list. It can contain several entities.

```lua
IsEntityInPlayerTargetingList(player: uint32, target: Entity): boolean
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `target` (Entity): Live target entity.

## Returns

Checks whether an entity belongs to a player targeting list. It can contain several entities.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInPlayerTargetingList(PlayerId(), PlayerPedId()))
```

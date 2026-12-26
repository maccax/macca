---
name: HasPlayerTargetingListEntity
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# HasPlayerTargetingListEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks membership in the player's targeting list. More than one entity can be listed.

```lua
HasPlayerTargetingListEntity(playerIndex: uint32, entity: Entity): boolean
```

## Parameters

- `playerIndex` (uint32): Local player index.
- `entity` (Entity): Entity in the world.

## Returns

Checks membership in the player's targeting list. More than one entity can be listed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- playerIndex: local player index
print(HasPlayerTargetingListEntity(playerIndex, PlayerPedId()))
```

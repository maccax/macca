---
name: HasPlayerTargetingListEntity
kind: native
category: PLAYER
status: stable
confidence: strong
---

# HasPlayerTargetingListEntity

Checks membership in the player's targeting list. More than one entity can be listed.

```lua
HasPlayerTargetingListEntity(playerIndex: uint32, entity: Entity): boolean
```

## Parameters

- `playerIndex` (uint32): Local player index.
- `entity` (Entity): Entity in the world.

## Returns

True if the entity is among the player's listed targets.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPlayerTargetingListEntity(0, PlayerPedId()))
```

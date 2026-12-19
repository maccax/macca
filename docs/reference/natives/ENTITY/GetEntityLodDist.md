---
name: GetEntityLodDist
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityLodDist

Returns the level-of-detail distance setting from 0 to 65535, or -1 for an unresolved entity.

```lua
GetEntityLodDist(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The level-of-detail distance setting from 0 to 65535, or -1 for an unresolved entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityLodDist(PlayerPedId()))
```

See also: SetEntityLodDist

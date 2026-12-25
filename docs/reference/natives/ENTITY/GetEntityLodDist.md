---
name: GetEntityLodDist
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityLodDist

Returns how far the entity is drawn, in metres.

```lua
GetEntityLodDist(entity: Entity): integer
```

## Parameters

- `entity` (Entity): The object, vehicle or character to look at.

## Returns

How far it is drawn, in metres: 0 to 65535, or -1 for an entity that does not exist.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityLodDist(PlayerPedId()))
```

See also: SetEntityLodDist

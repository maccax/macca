---
name: GetInteriorFromEntity
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# GetInteriorFromEntity

Returns the interior containing the entity, or zero if none is resolved.

```lua
GetInteriorFromEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

The interior number found by the lookup.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInteriorFromEntity(PlayerPedId()))
```

See also: IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive, GetInteriorFromCollision

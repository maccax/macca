---
name: GetInteriorFromEntity
kind: native
category: INTERIOR
status: experimental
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

Client only.

See also: IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive, GetInteriorFromCollision

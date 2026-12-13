---
name: GetRoomKeyFromEntity
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# GetRoomKeyFromEntity

Returns the room name key associated with the entity.

```lua
GetRoomKeyFromEntity(entity: Entity): Hash
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

The numeric room key associated with this entity.

## Notes

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive

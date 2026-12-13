---
name: GetKeyForEntityInRoom
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# GetKeyForEntityInRoom

Returns a key identifying the entity’s interior room, or zero when unavailable.

```lua
GetKeyForEntityInRoom(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

The numeric room key associated with this entity.

## Notes

Client only.

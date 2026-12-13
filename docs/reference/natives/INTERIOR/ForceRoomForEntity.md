---
name: ForceRoomForEntity
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# ForceRoomForEntity

Forces the entity's room assignment in the specified interior.

```lua
ForceRoomForEntity(entity: Entity, interior: integer): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No direct return value.

## Notes

Client only.

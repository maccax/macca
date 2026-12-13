---
name: IsEntityAttachedToAnyVehicle
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAttachedToAnyVehicle

Tests whether the attachment parent is a vehicle.

```lua
IsEntityAttachedToAnyVehicle(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the attachment parent is a vehicle.

## Notes

Client only.

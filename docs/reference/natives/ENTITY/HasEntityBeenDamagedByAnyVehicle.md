---
name: HasEntityBeenDamagedByAnyVehicle
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# HasEntityBeenDamagedByAnyVehicle

Tests whether the entity’s damage history includes a vehicle.

```lua
HasEntityBeenDamagedByAnyVehicle(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity’s damage history includes a vehicle.

## Notes

Client only.

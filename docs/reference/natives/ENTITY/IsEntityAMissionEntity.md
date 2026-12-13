---
name: IsEntityAMissionEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAMissionEntity

Tests whether the entity is managed as a mission entity.

```lua
IsEntityAMissionEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is managed as a mission entity.

## Notes

Client only.

See also: SetEntityAsMissionEntity, DoesThreadOwnThisEntity, SetVehicleAsNoLongerNeeded

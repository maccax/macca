---
name: DoesThreadOwnThisEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesThreadOwnThisEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests whether the current script thread owns the entity.

```lua
DoesThreadOwnThisEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the current script thread owns the entity.

## Notes

Client only.

See also: SetEntityAsMissionEntity, IsEntityAMissionEntity, SetVehicleAsNoLongerNeeded

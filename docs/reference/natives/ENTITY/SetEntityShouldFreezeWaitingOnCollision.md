---
name: SetEntityShouldFreezeWaitingOnCollision
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityShouldFreezeWaitingOnCollision

Controls whether the entity waits motionless for collision data.

```lua
SetEntityShouldFreezeWaitingOnCollision(entity: Entity, freezeWhileLoading: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `freezeWhileLoading` (boolean): True requests a freeze while collision data is pending. Observed values (1).

## Returns

No return value.

## Notes

Client only.

See also: FreezeEntityPosition, SetEntityLoadCollisionFlag, SetEntityCoordsAndHeading

---
name: SetEntityCollision
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityCollision

Changes collision handling for the entity.

```lua
SetEntityCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean, completeDisable: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Observed values (0, 1).
- `keepPhysics` (boolean): When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Observed values (0).
- `completeDisable` (boolean): Chooses the stronger disabling path when collisionEnabled is false. The effect depends on entity class. Observed values (0).

## Returns

No return value.

## Notes

Client only.

See also: SetEntityCompletelyDisableCollision, GetEntityCollisionDisabled, FreezeEntityPosition

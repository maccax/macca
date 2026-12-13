---
name: SetEntityDynamic
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityDynamic

Changes whether the entity participates in dynamic simulation.

```lua
SetEntityDynamic(entity: Entity, dynamic: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `dynamic` (boolean): True requests dynamic behaviour. False clears it. Observed values (1, 0).

## Returns

No return value.

## Notes

Client only.

See also: SetEntityCoordsAndHeadingNoOffset, SetEntityCollision

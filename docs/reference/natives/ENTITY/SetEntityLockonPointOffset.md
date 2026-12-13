---
name: SetEntityLockonPointOffset
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityLockonPointOffset

Offsets the point used to lock on to this entity.

```lua
SetEntityLockonPointOffset(entity: Entity, offset: vector3): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

No return value.

## Notes

Experimental client call.

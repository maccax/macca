---
name: SetEntityVelocity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityVelocity

Sets the entity’s world velocity in metres per second.

```lua
SetEntityVelocity(entity: Entity, velocity: vector3): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `velocity` (vector3): World-space velocity along x, y and z in metres per second.

## Returns

No return value.

## Notes

Client only.

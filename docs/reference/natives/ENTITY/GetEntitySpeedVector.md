---
name: GetEntitySpeedVector
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetEntitySpeedVector

Returns the velocity components in metres per second in the selected frame.

```lua
GetEntitySpeedVector(entity: Entity, relative: boolean): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `relative` (boolean): True expresses velocity along the entity’s axes. False uses world axes. Observed values (0).

## Returns

The velocity components in metres per second in the selected frame.

## Notes

Client only. Use relative velocity to distinguish forward and sideways motion.

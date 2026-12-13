---
name: GetEntityForwardVector
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetEntityForwardVector

Returns the entity’s forward axis in world coordinates.

```lua
GetEntityForwardVector(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The entity’s forward axis in world coordinates.

## Notes

Client only. The forward direction follows the local Y axis. An unresolved entity yields a zero vector.

See also: GetEntityForwardVectorYx, GetEntityBoneIndexByName, IsEntityTouchingEntity

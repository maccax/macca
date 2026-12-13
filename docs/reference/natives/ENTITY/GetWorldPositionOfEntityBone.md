---
name: GetWorldPositionOfEntityBone
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetWorldPositionOfEntityBone

Returns the position of the selected bone in world coordinates, in metres.

```lua
GetWorldPositionOfEntityBone(entity: Entity, boneIndex: integer): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `boneIndex` (integer): Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result. Observed values (41, 0).

## Returns

The position of the selected bone in world coordinates, in metres.

## Notes

Client only.

See also: GetEntityBoneIndexByName, GetHeadingOfEntityBone, GetEntityForwardVector

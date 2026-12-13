---
name: SetIkTarget
kind: native
category: PED
status: experimental
confidence: probable
---

# SetIkTarget

Assigns an inverse-kinematics target relative to a bone on an entity.

```lua
SetIkTarget(ped: Ped, ikIndex: integer, entity: Entity, boneId: integer, offset: vector3, flags: integer, blendInMs: integer, blendOutMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ikIndex` (integer): Inverse-kinematics effector index.
- `entity` (Entity): World entity used as the target or attachment reference.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
- `offset` (vector3): Translation in the local frame, in world distance units.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known.
- `blendInMs` (integer): Time to blend in the target, in milliseconds, time scale awaits confirmation.
- `blendOutMs` (integer): Time to blend out the target, in milliseconds, time scale awaits confirmation.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed

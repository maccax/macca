---
name: SetPedRagdollBoneScale
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedRagdollBoneScale

Sets the ragdoll scale associated with a bone.

```lua
SetPedRagdollBoneScale(ped: Ped, boneId: integer, scale: vector3): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
- `scale` (vector3): Scale on the x, y and z axes for the selected bone.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed

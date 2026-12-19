---
name: SetPedRagdollBoneScale
kind: native
category: PED
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedRagdollBoneScale(PlayerPedId(), 0, GetEntityCoords(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed

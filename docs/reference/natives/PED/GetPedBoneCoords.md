---
name: GetPedBoneCoords
kind: native
category: PED
status: experimental
confidence: verified
---

# GetPedBoneCoords

Returns the world position of an offset in the bone’s frame.

```lua
GetPedBoneCoords(ped: Ped, boneId: integer, offset: vector3): vector3
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton. Observed values include 21030.
- `offset` (vector3): Translation in the local frame, in world distance units.

## Returns

Bone position with the local offset applied, in world coordinates. The missing-bone path starts with a zero vector.

## Notes

Client only.

See also: GetPedBoneIndex, GetPedLastDamageBone

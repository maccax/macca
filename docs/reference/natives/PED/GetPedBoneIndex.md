---
name: GetPedBoneIndex
kind: native
category: PED
status: experimental
confidence: verified
---

# GetPedBoneIndex

Maps a bone identifier to an index in the current skeleton. Returns −1 if the lookup fails.

```lua
GetPedBoneIndex(ped: Ped, boneId: integer): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton. Observed values include 11569, 21030, 56200.

## Returns

Skeleton bone index, or −1 on failure.

## Notes

Client only.

See also: GetPedBoneCoords, GetPedLastDamageBone

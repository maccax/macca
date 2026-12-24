---
name: GetPedBoneIndex
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedBoneIndex

Maps a bone identifier to an index in the current skeleton. Returns -1 if the lookup fails.

```lua
GetPedBoneIndex(ped: Ped, boneId: integer): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton. Observed values include 11569, 21030, 56200.

## Returns

Skeleton bone index, or -1 on failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local me = PlayerPedId()
local bone = GetPedBoneIndex(me, 21030)
if bone >= 0 then print(GetWorldPositionOfEntityBone(me, bone)) end
```

See also: GetPedBoneCoords, GetPedLastDamageBone

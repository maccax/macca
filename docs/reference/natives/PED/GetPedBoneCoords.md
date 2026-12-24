---
name: GetPedBoneCoords
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedBoneCoords

Returns the world position of an offset in the bone's frame.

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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- where is this bone of the player, and a place ten centimetres above it?
local me = PlayerPedId()
print(GetPedBoneCoords(me, 21030, vector3(0.0, 0.0, 0.0)), GetPedBoneCoords(me, 21030, vector3(0.0, 0.0, 0.1)))
```

See also: GetPedBoneIndex, GetPedLastDamageBone

---
name: PointCamAtPedBone
kind: native
category: CAM
status: stable
confidence: verified
---

# PointCamAtPedBone

Points the camera at a ped bone with an offset.

```lua
PointCamAtPedBone(camera: integer, ped: Ped, boneIndex: integer, offset: vector3, relative: boolean): void
```

## Parameters

- `camera` (integer): Script camera ID.
- `ped` (Ped): A ped in the world.
- `boneIndex` (integer): Valid ped bone index.
- `offset` (vector3): Target offset.
- `relative` (boolean): Apply the offset in relative coordinates.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the camera turns to the ped.

## Example

```lua
-- the camera keeps looking at the head of the player
local function watchMyHead(cam)
    local me = PlayerPedId()
    PointCamAtPedBone(cam, me, GetPedBoneIndex(me, 21030), vector3(0.0, 0.0, 0.0), true)
end
```

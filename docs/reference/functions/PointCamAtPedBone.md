---
name: PointCamAtPedBone
kind: function
category: CAMERA
status: stable
confidence: strong
---

# PointCamAtPedBone

Points a camera at a bone of a ped, now.

```lua
PointCamAtPedBone(cam: integer, ped: Ped, bone: integer, x?: number, y?: number, z?: number): void
```

## Parameters

- `cam` (integer): The camera.
- `ped` (Ped): The ped.
- `bone` (integer): The bone.
- `x` (number): Offset.
- `y` (number): Offset.
- `z` (number): Offset.

## Returns

No return value.

## Notes

Client only. To call at every frame: the ped moves. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
PointCamAtPedBone(cam, ped, bone, 0.0, 0.0, 0.0)
```

See also: PointCamAtCoord, GetPedBoneCoords

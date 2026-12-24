---
name: CreateVolumeByHash
kind: native
category: VOLUME
status: stable
confidence: strong
---

# CreateVolumeByHash

Creates a volume from its shape and transform and returns its handle.

```lua
CreateVolumeByHash(shapeHash: Hash, center: vector3, rotation: vector3, scale: vector3): integer
```

## Parameters

- `shapeHash` (Hash): Volume shape key. Known examples are volBox (0x9FDE1AC6), volSphere (0xE63A0D71) and volCylinder (0x27ACC35B).
- `center` (vector3): World-space location as x, y and z in world distance units.
- `rotation` (vector3): Rotation about the three local axes, in degrees. The axis order is unconfirmed.
- `scale` (vector3): Positive x, y and z shape dimensions. Their interpretation as full or half extents depends on the primitive.

## Returns

A handle for the newly created volume.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a zone of ten metres by ten, four metres high, around the player
local zone = CreateVolumeByHash('volBox', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(10.0, 10.0, 4.0))
print(zone)
```

See also: DoesVolumeExist, DeleteVolume, IsPointInVolume, GetVolumeCoords

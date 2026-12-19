---
name: GetVolumeBounds
kind: native
category: VOLUME
status: experimental
confidence: verified
---

# GetVolumeBounds

Writes the two opposite corners of the volume's bounding box.

```lua
GetVolumeBounds(volume: integer): (vector3, vector3)
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

- `lower` (vector3): First corner in world space.
- `upper` (vector3): Opposite corner in world space.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

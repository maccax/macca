---
name: IsPointInVolume
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# IsPointInVolume

Tests whether a world point lies inside the volume.

```lua
IsPointInVolume(volume: integer, position: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True when the point is inside the volume.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, GetVolumeCoords

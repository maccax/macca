---
name: GetVolumeCoords
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumeCoords

Returns the volume’s world position. A failed lookup yields a zero vector.

```lua
GetVolumeCoords(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

A three-component position in world coordinates.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

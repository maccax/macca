---
name: GetVolumeScale
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumeScale

Returns the volume’s scale along its three local axes. Failure yields a zero vector.

```lua
GetVolumeScale(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Three local-axis scale components. A failed lookup gives a zero vector.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

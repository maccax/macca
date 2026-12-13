---
name: GetVolumeRotation
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumeRotation

Reads the volume's rotation about its three axes.

```lua
GetVolumeRotation(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Three components describing the volume's orientation.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

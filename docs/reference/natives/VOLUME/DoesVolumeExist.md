---
name: DoesVolumeExist
kind: native
category: VOLUME
status: experimental
confidence: verified
---

# DoesVolumeExist

Checks for a registered volume. The invalid handle −1 returns false.

```lua
DoesVolumeExist(volume: integer): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

True for a registered volume. An invalid handle, including −1, gives false.

## Notes

Client only.

See also: DeleteVolume, CreateVolumeByHash, IsPointInVolume, GetVolumeCoords

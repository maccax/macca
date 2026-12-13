---
name: DeleteVolume
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# DeleteVolume

Releases the specified volume from the script’s volume registry.

```lua
DeleteVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

No direct return value.

## Notes

Client only.

See also: DoesVolumeExist, CreateVolumeByHash, IsPointInVolume, GetVolumeCoords

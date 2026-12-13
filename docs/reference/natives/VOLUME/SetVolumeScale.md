---
name: SetVolumeScale
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# SetVolumeScale

Changes scale on the volume’s three axes and reports success.

```lua
SetVolumeScale(volume: integer, scale: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `scale` (vector3): Scale along the volume’s three local axes. How each component maps to full or half extents depends on the shape.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

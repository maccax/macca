---
name: SetVolumeRotation
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# SetVolumeRotation

Sets the volume orientation and reports whether the change was accepted.

```lua
SetVolumeRotation(volume: integer, rotation: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `rotation` (vector3): Rotation about the three local axes, in radians. The axis order is unconfirmed.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

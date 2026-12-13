---
name: GetVolumeBounds
kind: native
category: VOLUME
status: experimental
confidence: guess
---

# GetVolumeBounds

Writes the two opposite corners of the volume’s bounding box.

```lua
GetVolumeBounds(volume: integer, lower: out vector3, upper: out vector3): void
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `lower` (out vector3): Writable corner with minimum x, y and z in world coordinates.
- `upper` (out vector3): Writable corner with maximum x, y and z in world coordinates.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

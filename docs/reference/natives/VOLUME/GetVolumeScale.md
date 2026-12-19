---
name: GetVolumeScale
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumeScale

Returns the volume's scale along its three local axes. Failure yields a zero vector.

```lua
GetVolumeScale(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Three local-axis scale components. A failed lookup gives a zero vector.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeScale(0))
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

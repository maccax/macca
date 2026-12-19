---
name: GetVolumeCoords
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumeCoords

Returns the volume's world position. A failed lookup yields a zero vector.

```lua
GetVolumeCoords(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

A three-component position in world coordinates.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeCoords(0))
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

---
name: IsPointInVolume
kind: native
category: VOLUME
status: stable
confidence: strong
---

# IsPointInVolume

Tests whether a world point lies inside the volume.

```lua
IsPointInVolume(volume: integer, position: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True when the point is inside the volume.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointInVolume(0, GetEntityCoords(PlayerPedId())))
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, GetVolumeCoords

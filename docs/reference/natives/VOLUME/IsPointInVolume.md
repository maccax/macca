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
-- ten metres by ten, four metres high, around the player
local zone = CreateVolumeByHash('volBox', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(10.0, 10.0, 4.0))
print(IsPointInVolume(zone, GetEntityCoords(PlayerPedId())))
DeleteVolume(zone)
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, GetVolumeCoords

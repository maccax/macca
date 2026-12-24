---
name: GetVolumeBounds
kind: native
category: VOLUME
status: stable
confidence: verified
---

# GetVolumeBounds

Writes the two opposite corners of the volume's bounding box.

```lua
GetVolumeBounds(volume: integer): (vector3, vector3)
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

- `lower` (vector3): First corner in world space.
- `upper` (vector3): Opposite corner in world space.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- ten metres by ten, four metres high, around the player
local zone = CreateVolumeByHash('volBox', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(10.0, 10.0, 4.0))
local lower, upper = GetVolumeBounds(zone)
print(lower, upper)
DeleteVolume(zone)
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

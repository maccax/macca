---
name: AddBoundsToAggregateVolume
kind: native
category: VOLUME
status: stable
confidence: strong
---

# AddBoundsToAggregateVolume

Adds a volume's bounds to a composite volume.

```lua
AddBoundsToAggregateVolume(aggregate: integer, volume: integer): void
```

## Parameters

- `aggregate` (integer): Handle of the destination composite volume.
- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- ten metres by ten, four metres high, around the player
local zone = CreateVolumeByHash('volBox', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(10.0, 10.0, 4.0))
local both = CreateVolumeAggregate()
AddBoundsToAggregateVolume(both, zone)
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

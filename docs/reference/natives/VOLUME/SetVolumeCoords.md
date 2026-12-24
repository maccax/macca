---
name: SetVolumeCoords
kind: native
category: VOLUME
status: stable
confidence: strong
---

# SetVolumeCoords

Moves the volume's center and reports whether the move was accepted.

```lua
SetVolumeCoords(volume: integer, position: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(SetVolumeCoords(zone, GetEntityCoords(PlayerPedId())))
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

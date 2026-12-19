---
name: DeleteVolume
kind: native
category: VOLUME
status: stable
confidence: strong
---

# DeleteVolume

Releases the specified volume from the script's volume registry.

```lua
DeleteVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteVolume(0)
```

See also: DoesVolumeExist, CreateVolumeByHash, IsPointInVolume, GetVolumeCoords

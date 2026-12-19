---
name: DoesVolumeExist
kind: native
category: VOLUME
status: stable
confidence: verified
---

# DoesVolumeExist

Checks for a registered volume. The invalid handle -1 returns false.

```lua
DoesVolumeExist(volume: integer): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

True for a registered volume. An invalid handle, including -1, gives false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesVolumeExist(0))
```

See also: DeleteVolume, CreateVolumeByHash, IsPointInVolume, GetVolumeCoords

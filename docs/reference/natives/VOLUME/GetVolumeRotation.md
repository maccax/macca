---
name: GetVolumeRotation
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumeRotation

Reads the volume's rotation about its three axes.

```lua
GetVolumeRotation(volume: integer): vector3
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Three components describing the volume's orientation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetVolumeRotation(0))
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

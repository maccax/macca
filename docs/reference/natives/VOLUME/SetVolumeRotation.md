---
name: SetVolumeRotation
kind: native
category: VOLUME
status: stable
confidence: strong
---

# SetVolumeRotation

Sets the volume orientation and reports whether the change was accepted.

```lua
SetVolumeRotation(volume: integer, rotation: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `rotation` (vector3): Rotation about the three local axes, in degrees. The axis order is not confirmed yet.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a zone turned by 45 degrees
local function turn(zone)
    return SetVolumeRotation(zone, vector3(0.0, 0.0, 45.0))
end
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

---
name: SetVolumeScale
kind: native
category: VOLUME
status: stable
confidence: strong
---

# SetVolumeScale

Changes scale on the volume's three axes and reports success.

```lua
SetVolumeScale(volume: integer, scale: vector3): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `scale` (vector3): Scale along the volume's three local axes. How each component maps to full or half extents depends on the shape.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a zone that grows to twenty metres by twenty
local function grow(zone)
    return SetVolumeScale(zone, vector3(20.0, 20.0, 4.0))
end
```

See also: DoesVolumeExist, DeleteVolume, CreateVolumeByHash, IsPointInVolume

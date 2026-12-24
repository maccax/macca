---
name: SetParticleFxLoopedOffsets
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedOffsets

Sets the local offset and rotation of a looped particle effect. Supply all three angles in degrees.

```lua
SetParticleFxLoopedOffsets(effect: integer, offset: vector3, rotation: vector3): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `offset` (vector3): Displacement along x, y and z in metres, measured from the attachment or target position.
- `rotation` (vector3): The rotation, in degrees.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- smoke: the number StartParticleFxLoopedAtCoord gave
local function higher(smoke)
    SetParticleFxLoopedOffsets(smoke, vector3(0.0, 0.0, 1.0), vector3(0.0, 0.0, 0.0))
end
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

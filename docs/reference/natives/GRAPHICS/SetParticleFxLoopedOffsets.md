---
name: SetParticleFxLoopedOffsets
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedOffsets

Sets the local offset and rotation of a looped particle effect. Supply all three angles in radians.

```lua
SetParticleFxLoopedOffsets(effect: integer, offset: vector3, rotationRadians: vector3): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `offset` (vector3): Displacement along x, y and z in metres, measured from the attachment or target position.
- `rotationRadians` (vector3): The rotation, in radians.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxLoopedOffsets(effect, offset, rotationRadians)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

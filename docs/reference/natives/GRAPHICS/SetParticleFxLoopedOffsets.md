---
name: SetParticleFxLoopedOffsets
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedOffsets

Sets position and rotation offsets of a looped particle effect.

```lua
SetParticleFxLoopedOffsets(effect: integer, offset: vector3, rotation: vector3): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `offset` (vector3): Displacement along x, y and z in metres, measured from the attachment or target position.
- `rotation` (vector3): Euler rotation in degrees about x, y and z.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxLoopedOffsets(0, GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()))
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

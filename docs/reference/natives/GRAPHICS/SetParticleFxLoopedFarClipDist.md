---
name: SetParticleFxLoopedFarClipDist
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedFarClipDist

Sets the far clipping distance for a looped particle effect.

```lua
SetParticleFxLoopedFarClipDist(effect: integer, distance: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `distance` (number): Distance in world metres.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- effect: the number StartParticleFxLoopedAtCoord gave.
SetParticleFxLoopedFarClipDist(effect, 1.0)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

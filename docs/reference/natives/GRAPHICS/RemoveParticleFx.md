---
name: RemoveParticleFx
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RemoveParticleFx

Removes the specified particle effect.

```lua
RemoveParticleFx(effect: integer): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- effect: the number StartParticleFxLoopedAtCoord gave.
RemoveParticleFx(effect)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, SetParticleFxLoopedEvolution

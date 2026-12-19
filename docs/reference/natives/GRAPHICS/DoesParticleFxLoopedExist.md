---
name: DoesParticleFxLoopedExist
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# DoesParticleFxLoopedExist

Checks whether a looped particle effect still exists.

```lua
DoesParticleFxLoopedExist(effect: integer): boolean
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.

## Returns

True if a looped particle effect still exists.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesParticleFxLoopedExist(0))
```

See also: UseParticleFxAsset, StopParticleFxLooped, RemoveParticleFx, SetParticleFxLoopedEvolution

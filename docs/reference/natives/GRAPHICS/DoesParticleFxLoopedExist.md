---
name: DoesParticleFxLoopedExist
kind: native
category: GRAPHICS
status: experimental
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

Client only.

See also: UseParticleFxAsset, StopParticleFxLooped, RemoveParticleFx, SetParticleFxLoopedEvolution

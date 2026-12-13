---
name: StopParticleFxLooped
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# StopParticleFxLooped

Stops a looped particle effect by handle.

```lua
StopParticleFxLooped(effect: integer): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.

## Returns

No return value.

## Notes

Only the effect handle is consumed.

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, RemoveParticleFx, SetParticleFxLoopedEvolution

---
name: SetParticleFxLoopedScale
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxLoopedScale

Changes the size multiplier of a looped particle effect.

```lua
SetParticleFxLoopedScale(effect: integer, particleScale: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `particleScale` (number): Size multiplier clamped to 0 to 50. Observed value 0.

## Returns

No return value.

## Notes

Client only.

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

---
name: SetParticleFxLoopedAlpha
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxLoopedAlpha

Changes the opacity of a looped particle effect.

```lua
SetParticleFxLoopedAlpha(effect: integer, alpha: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `alpha` (number): Opacity factor, ordinarily 0 transparent to 1 opaque.

## Returns

No return value.

## Notes

Client only.

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

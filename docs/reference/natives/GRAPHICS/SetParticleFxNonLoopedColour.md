---
name: SetParticleFxNonLoopedColour
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxNonLoopedColour

Sets colour factors for subsequent non-looped particle effects.

```lua
SetParticleFxNonLoopedColour(redFactor: number, greenFactor: number, blueFactor: number): void
```

## Parameters

- `redFactor` (number): Red particle colour factor, ordinarily 0 to 1.
- `greenFactor` (number): Green particle colour factor, ordinarily 0 to 1.
- `blueFactor` (number): Blue particle colour factor, ordinarily 0 to 1.

## Returns

No return value.

## Notes

Client only.

See also: ResetParticleFxOverride, SetParticleFxBulletImpactScale, SetParticleFxNonLoopedAlpha, SetParticleFxOverride

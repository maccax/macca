---
name: SetParticleFxBulletImpactScale
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxBulletImpactScale

Sets the particle size multiplier for bullet impacts.

```lua
SetParticleFxBulletImpactScale(scale: number): void
```

## Parameters

- `scale` (number): Dimensionless size multiplier.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxBulletImpactScale(1.0)
```

See also: ResetParticleFxOverride, SetParticleFxNonLoopedAlpha, SetParticleFxNonLoopedColour, SetParticleFxOverride

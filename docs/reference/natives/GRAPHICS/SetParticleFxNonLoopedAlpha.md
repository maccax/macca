---
name: SetParticleFxNonLoopedAlpha
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxNonLoopedAlpha

Sets the opacity of the next non-looped particle effect. Call it again for each effect.

```lua
SetParticleFxNonLoopedAlpha(alpha: number): void
```

## Parameters

- `alpha` (number): Opacity factor, ordinarily 0 transparent to 1 opaque.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxNonLoopedAlpha(1.0)
```

See also: ResetParticleFxOverride, SetParticleFxBulletImpactScale, SetParticleFxNonLoopedColour, SetParticleFxOverride

---
name: SetParticleFxNonLoopedColour
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxNonLoopedColour

Sets colour factors for subsequent non-looped particle effects.

```lua
SetParticleFxNonLoopedColour(redFactor: number, greenFactor: number, blueFactor: number): void
```

## Parameters

- `redFactor` (number): Red particle colour factor, ordinarily 0-1.
- `greenFactor` (number): Green particle colour factor, ordinarily 0-1.
- `blueFactor` (number): Blue particle colour factor, ordinarily 0-1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxNonLoopedColour(1.0, 1.0, 1.0)
```

See also: ResetParticleFxOverride, SetParticleFxBulletImpactScale, SetParticleFxNonLoopedAlpha, SetParticleFxOverride

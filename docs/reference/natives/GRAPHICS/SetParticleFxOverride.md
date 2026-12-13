---
name: SetParticleFxOverride
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxOverride

Substitutes one named particle effect for another.

```lua
SetParticleFxOverride(assetHash: Hash, replacementHash: Hash): void
```

## Parameters

- `assetHash` (Hash): 32-bit identifier of the particle asset.
- `replacementHash` (Hash): 32-bit identifier of the replacement particle effect.

## Returns

No return value.

## Notes

Client only.

See also: ResetParticleFxOverride, SetParticleFxBulletImpactScale, SetParticleFxNonLoopedAlpha, SetParticleFxNonLoopedColour

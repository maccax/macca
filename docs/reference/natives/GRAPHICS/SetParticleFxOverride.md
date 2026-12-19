---
name: SetParticleFxOverride
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetParticleFxOverride(assetHash, replacementHash)
```

See also: ResetParticleFxOverride, SetParticleFxBulletImpactScale, SetParticleFxNonLoopedAlpha, SetParticleFxNonLoopedColour

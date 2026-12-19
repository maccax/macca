---
name: ResetParticleFxOverride
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ResetParticleFxOverride

Clears the particle-effect override for the specified name.

```lua
ResetParticleFxOverride(assetHash: Hash): void
```

## Parameters

- `assetHash` (Hash): 32-bit identifier of the particle asset.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetParticleFxOverride(assetHash)
```

See also: SetParticleFxBulletImpactScale, SetParticleFxNonLoopedAlpha, SetParticleFxNonLoopedColour, SetParticleFxOverride

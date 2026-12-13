---
name: UseParticleFxAsset
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# UseParticleFxAsset

Selects a particle asset before starting its effects.

```lua
UseParticleFxAsset(assetHash: Hash): void
```

## Parameters

- `assetHash` (Hash): 32-bit identifier of the particle asset. Examples include 0xFE711564 and 0x26DAEB37.

## Returns

No return value.

## Notes

Select the asset immediately before starting the effect.

See also: DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx, SetParticleFxLoopedEvolution

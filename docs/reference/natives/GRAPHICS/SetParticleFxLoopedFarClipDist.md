---
name: SetParticleFxLoopedFarClipDist
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxLoopedFarClipDist

Sets the far clipping distance for a looped particle effect.

```lua
SetParticleFxLoopedFarClipDist(effect: integer, distance: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `distance` (number): Distance in world metres.

## Returns

No return value.

## Notes

Client only.

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

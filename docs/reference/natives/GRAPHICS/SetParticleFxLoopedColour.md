---
name: SetParticleFxLoopedColour
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetParticleFxLoopedColour

Sets the RGB colour factors of a looped particle effect.

```lua
SetParticleFxLoopedColour(effect: integer, redFactor: number, greenFactor: number, blueFactor: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `redFactor` (number): Red particle colour factor, ordinarily 0 to 1.
- `greenFactor` (number): Green particle colour factor, ordinarily 0 to 1.
- `blueFactor` (number): Blue particle colour factor, ordinarily 0 to 1.

## Returns

No return value.

## Notes

Client only.

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

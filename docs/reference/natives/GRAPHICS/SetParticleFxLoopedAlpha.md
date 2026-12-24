---
name: SetParticleFxLoopedAlpha
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedAlpha

Changes the opacity of a looped particle effect.

```lua
SetParticleFxLoopedAlpha(effect: integer, alpha: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `alpha` (number): Opacity factor, ordinarily 0 transparent to 1 opaque.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- effect: the number StartParticleFxLoopedAtCoord gave.
SetParticleFxLoopedAlpha(effect, 1.0)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

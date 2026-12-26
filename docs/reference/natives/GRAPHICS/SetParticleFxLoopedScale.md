---
name: SetParticleFxLoopedScale
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedScale

Changes the size multiplier of a looped particle effect.

```lua
SetParticleFxLoopedScale(effect: integer, particleScale: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `particleScale` (number): Size multiplier clamped to 0-50. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- effect: the number StartParticleFxLoopedAtCoord gave.
SetParticleFxLoopedScale(effect, 1.0)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

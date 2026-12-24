---
name: SetParticleFxLoopedEvolution
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedEvolution

Sets a named evolution parameter on a looped particle effect.

```lua
SetParticleFxLoopedEvolution(effect: integer, evolutionHash: Hash, value: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `evolutionHash` (Hash): 32-bit name hash of a property defined by the particle effect.
- `value` (number): Value assigned to the named evolution channel. Its scale depends on the effect.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- effect: the number StartParticleFxLoopedAtCoord gave.
SetParticleFxLoopedEvolution(effect, evolutionHash, 1.0)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx

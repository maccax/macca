---
name: SetDriverRacingModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetDriverRacingModifier

Adjusts the ped's racing behaviour.

```lua
SetDriverRacingModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Racing modifier from 0 to 1 inclusive. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDriverRacingModifier(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed

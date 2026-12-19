---
name: SetPedMoveRateOverride
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMoveRateOverride

Overrides the movement rate from 0 to 1.15 inclusive. Values outside this range are ignored.

```lua
SetPedMoveRateOverride(ped: Ped, moveRate: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `moveRate` (number): Requested movement rate.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMoveRateOverride(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed

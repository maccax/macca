---
name: SetPedMoveRateOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMoveRateOverride

Overrides the ped’s movement rate.

```lua
SetPedMoveRateOverride(ped: Ped, moveRate: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `moveRate` (number): Requested movement rate.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

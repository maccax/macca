---
name: SetDriverRacingModifier
kind: native
category: PED
status: experimental
confidence: strong
---

# SetDriverRacingModifier

Adjusts the ped’s racing behaviour.

```lua
SetDriverRacingModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Racing modifier from 0 to 1 inclusive. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

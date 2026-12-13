---
name: SetDriverAggressiveness
kind: native
category: PED
status: experimental
confidence: strong
---

# SetDriverAggressiveness

Sets driving aggressiveness for the ped.

```lua
SetDriverAggressiveness(ped: Ped, aggressiveness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `aggressiveness` (number): Driving aggressiveness from 0 to 1 inclusive. Values outside this range are ignored. Observed values include 1, 0.9, 0.95.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed

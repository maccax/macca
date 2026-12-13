---
name: SetHealthRechargeMultiplier
kind: native
category: PED
status: experimental
confidence: strong
---

# SetHealthRechargeMultiplier

Sets the ped’s health recovery multiplier.

```lua
SetHealthRechargeMultiplier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale. Observed values include 1.

## Returns

No return value.

## Notes

Client only.

See also: GetPedMaxHealth, SetPedMaxHealth

---
name: SetPedMaxHealth
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMaxHealth

Sets the ped's maximum health.

```lua
SetPedMaxHealth(ped: Ped, healthPoints: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `healthPoints` (integer): Maximum health in whole health points.

## Returns

No return value.

## Notes

Client only.

See also: SetHealthRechargeMultiplier, GetPedMaxHealth

---
name: GetPedMaxHealth
kind: native
category: PED
status: experimental
confidence: verified
---

# GetPedMaxHealth

Reads the ped's maximum health in whole health points. An unresolved ped yields zero.

```lua
GetPedMaxHealth(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Maximum health rounded toward zero, in health points.

## Notes

Client only.

See also: SetHealthRechargeMultiplier, SetPedMaxHealth

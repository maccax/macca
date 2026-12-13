---
name: GetStaminaRechargeMultiplier
kind: native
category: PED
status: experimental
confidence: strong
---

# GetStaminaRechargeMultiplier

Reads the ped’s stamina recovery multiplier.

```lua
GetStaminaRechargeMultiplier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s stamina recovery multiplier.

## Notes

Client only.

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina

---
name: GetStaminaDepletionMultiplier
kind: native
category: PED
status: experimental
confidence: strong
---

# GetStaminaDepletionMultiplier

Reads the ped’s stamina depletion multiplier.

```lua
GetStaminaDepletionMultiplier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s stamina depletion multiplier.

## Notes

Client only.

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina

---
name: SetStaminaDepletionMultiplier
kind: native
category: PED
status: experimental
confidence: verified
---

# SetStaminaDepletionMultiplier

Sets the rate at which the ped spends stamina.

```lua
SetStaminaDepletionMultiplier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Nonnegative stamina scaling factor. A negative input is ignored. Observed values include 1.

## Returns

No return value.

## Notes

Client only.

See also: RestorePedStamina, ResetPedStamina, SetStaminaRechargeMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

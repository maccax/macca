---
name: SetStaminaRechargeMultiplier
kind: native
category: PED
status: experimental
confidence: verified
---

# SetStaminaRechargeMultiplier

Sets the rate at which the ped regains stamina.

```lua
SetStaminaRechargeMultiplier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Nonnegative stamina scaling factor. A negative input is ignored.

## Returns

No return value.

## Notes

Client only.

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

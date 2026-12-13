---
name: ChangePedStamina
kind: native
category: PED
status: experimental
confidence: strong
---

# ChangePedStamina

Applies a stamina change to the ped and returns a Boolean result.

```lua
ChangePedStamina(ped: Ped, staminaDelta: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `staminaDelta` (number): Signed change to stamina.

## Returns

true when a stamina component was found and the change was submitted.

## Notes

Client only.

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, GetStaminaDepletionMultiplier

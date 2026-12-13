---
name: RestorePedStamina
kind: native
category: PED
status: experimental
confidence: verified
---

# RestorePedStamina

Restores the specified amount of stamina.

```lua
RestorePedStamina(ped: Ped, stamina: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `stamina` (number): Stamina amount, 0 through 100 inclusive. Observed values include 1.

## Returns

No return value.

## Notes

Client only.

See also: ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

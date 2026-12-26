---
name: RestorePedStamina
kind: native
category: PED
status: experimental
confidence: verified
---

# RestorePedStamina

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Restores the specified amount of stamina.

```lua
RestorePedStamina(ped: Ped, stamina: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `stamina` (number): Stamina amount, 0 through 100 inclusive. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only.

See also: ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

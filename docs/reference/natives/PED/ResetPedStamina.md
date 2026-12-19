---
name: ResetPedStamina
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedStamina

Resets the ped's stamina.

```lua
ResetPedStamina(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPedStamina(PlayerPedId())
```

See also: RestorePedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

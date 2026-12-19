---
name: GetStaminaDepletionMultiplier
kind: native
category: PED
status: stable
confidence: strong
---

# GetStaminaDepletionMultiplier

Reads the ped's stamina depletion multiplier.

```lua
GetStaminaDepletionMultiplier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's stamina depletion multiplier.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetStaminaDepletionMultiplier(PlayerPedId()))
```

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, ChangePedStamina

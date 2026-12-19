---
name: ChangePedStamina
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ChangePedStamina(PlayerPedId(), 1.0))
```

See also: RestorePedStamina, ResetPedStamina, SetStaminaDepletionMultiplier, SetStaminaRechargeMultiplier, GetStaminaDepletionMultiplier

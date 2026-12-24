---
name: SetStaminaDepletionMultiplier
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetStaminaDepletionMultiplier(PlayerPedId(), 1.0)
```

See also: RestorePedStamina, ResetPedStamina, SetStaminaRechargeMultiplier, ChangePedStamina, GetStaminaDepletionMultiplier

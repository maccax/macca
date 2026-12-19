---
name: SetPedToPlayerWeaponDamageModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedToPlayerWeaponDamageModifier

Sets weapon damage scaling from the ped to the player.

```lua
SetPedToPlayerWeaponDamageModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedToPlayerWeaponDamageModifier(PlayerPedId(), 1.0)
```

See also: GetPedToPlayerWeaponDamageModifier

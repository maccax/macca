---
name: SetPedToPlayerWeaponDamageModifier
kind: native
category: PED
status: experimental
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

Client only.

See also: GetPedToPlayerWeaponDamageModifier

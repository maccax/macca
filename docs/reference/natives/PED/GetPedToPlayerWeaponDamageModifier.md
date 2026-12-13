---
name: GetPedToPlayerWeaponDamageModifier
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedToPlayerWeaponDamageModifier

Reads the modifier for weapon damage dealt by this ped to the player.

```lua
GetPedToPlayerWeaponDamageModifier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Modifier for weapon damage dealt by this ped to the player.

## Notes

Client only.

See also: SetPedToPlayerWeaponDamageModifier

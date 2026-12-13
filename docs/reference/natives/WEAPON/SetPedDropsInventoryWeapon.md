---
name: SetPedDropsInventoryWeapon
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetPedDropsInventoryWeapon

Queues the matching inventory weapon for a drop.

```lua
SetPedDropsInventoryWeapon(ped: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

No return value.

## Notes

Client only.

See also: MakePedDropWeapon, SetAllowAnyWeaponDrop, SetPedDropsWeaponsWhenDead

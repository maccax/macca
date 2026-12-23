---
name: SetPedDropsInventoryWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetPedDropsInventoryWeapon

Makes a ped drop a weapon by its name: it stays on the ground, to be picked up.

```lua
SetPedDropsInventoryWeapon(ped: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026. To make it disappear instead: RemoveWeaponFromPed.

## Example

```lua
SetPedDropsInventoryWeapon(PlayerPedId(), 'weaponspec_pistol_service_default')
```

See also: MakePedDropWeapon, SetAllowAnyWeaponDrop, SetPedDropsWeaponsWhenDead

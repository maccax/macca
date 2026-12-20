---
name: SetPedDropsInventoryWeapon
kind: native
category: WEAPON
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDropsInventoryWeapon(PlayerPedId(), 'weaponspec_pistol_service_default')
```

See also: MakePedDropWeapon, SetAllowAnyWeaponDrop, SetPedDropsWeaponsWhenDead

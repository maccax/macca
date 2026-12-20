---
name: SetAmmoTypeForPedWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetAmmoTypeForPedWeapon

Selects a compatible ammunition type for a weapon in the character's inventory.

```lua
SetAmmoTypeForPedWeapon(ped: Ped, weaponHash: Hash, ammoType: Hash): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.
- `ammoType` (Hash): Ammunition definition supported by this weapon. An incompatible type leaves the configuration unchanged.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAmmoTypeForPedWeapon(PlayerPedId(), 'weaponspec_pistol_service_default', ammoType)
```

See also: GetAmmoRecommendedTypeForWeapon, GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon

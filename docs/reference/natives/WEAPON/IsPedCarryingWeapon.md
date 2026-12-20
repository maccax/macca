---
name: IsPedCarryingWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsPedCarryingWeapon

Checks for a matching weapon instance in the character's inventory.

```lua
IsPedCarryingWeapon(ped: Ped, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the inventory lookup finds a matching weapon.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedCarryingWeapon(PlayerPedId(), 'weaponspec_pistol_service_default'))
```

See also: GiveWeaponCollectionToPed, HasPedGotWeapon

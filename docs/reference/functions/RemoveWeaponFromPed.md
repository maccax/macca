---
name: RemoveWeaponFromPed
kind: function
category: WEAPON
status: stable
confidence: verified
---

# RemoveWeaponFromPed

Takes a weapon from a ped, in hand or put away. Nothing is left on the ground, and the rounds stay.

```lua
RemoveWeaponFromPed(ped: Ped, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to take the weapon from.
- `weaponHash` (Hash): Name or hash of the weapon, for example weaponspec_pistol_polymer_default.

## Returns

No return value.

## Notes

Client only. It also takes the weapons the game itself gave the ped: the pistol of the start, the gun of a guard. Those belong to them, and RemoveWeaponFromPedByGuid cannot take them. Unknown weapons and weapons they do not have: nothing happens.

## Example

```lua
RemoveWeaponFromPed(PlayerPedId(), 'weaponspec_pistol_polymer_default')
```

See also: RemoveAllPedWeapons, MakePedDropWeapon, HasPedGotWeapon, RemoveAllPedAmmo

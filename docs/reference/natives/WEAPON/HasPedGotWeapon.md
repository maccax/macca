---
name: HasPedGotWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# HasPedGotWeapon

Checks whether the ped possesses the specified weapon.

```lua
HasPedGotWeapon(ped: Ped, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.

## Returns

true if the ped possesses the specified weapon, otherwise false.

## Notes

Client only.

## Example

```lua
print(HasPedGotWeapon(PlayerPedId(), GetPedCurrentHeldWeapon(PlayerPedId())))
```

See also: SetCurrentPedWeapon, GiveWeapon, GetPedCurrentHeldWeapon, IsPedArmed

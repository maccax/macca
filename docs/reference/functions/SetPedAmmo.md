---
name: SetPedAmmo
kind: function
category: WEAPON
status: stable
confidence: verified
---

# SetPedAmmo

Sets the ammunition a ped has for this weapon.

```lua
SetPedAmmo(ped: Ped, weapon: Hash, ammo: integer): void
```

## Parameters

- `ped` (Ped): The ped.
- `weapon` (Hash): The weapon, its weaponspec_ name or hash.
- `ammo` (integer): Number of rounds.

## Returns

No return value.

## Notes

Client only. Weapons that use the same ammunition share it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetPedAmmo(PlayerPedId(), GetSelectedPedWeapon(PlayerPedId()), 60)
```

See also: GetAmmoInPedWeapon, AddAmmoToPed, SetPedAmmoByType

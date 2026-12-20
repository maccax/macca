---
name: AddAmmoToPed
kind: function
category: WEAPON
status: stable
confidence: verified
---

# AddAmmoToPed

Gives ammunition for this weapon.

```lua
AddAmmoToPed(ped: Ped, weapon: Hash, ammo: integer): void
```

## Parameters

- `ped` (Ped): The ped.
- `weapon` (Hash): The weapon, its weaponspec_ name or hash.
- `ammo` (integer): Number of rounds.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
AddAmmoToPed(PlayerPedId(), GetSelectedPedWeapon(PlayerPedId()), 30)
```

See also: SetPedAmmo, GetAmmoInPedWeapon

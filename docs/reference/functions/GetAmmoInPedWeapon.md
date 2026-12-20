---
name: GetAmmoInPedWeapon
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GetAmmoInPedWeapon

Gives the ammunition a ped has for this weapon.

```lua
GetAmmoInPedWeapon(ped: Ped, weapon: Hash): integer
```

## Parameters

- `ped` (Ped): The ped.
- `weapon` (Hash): The weapon, its weaponspec_ name or hash.

## Returns

The rounds.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetAmmoInPedWeapon(PlayerPedId(), GetSelectedPedWeapon(PlayerPedId())))
```

See also: SetPedAmmo, GetPedAmmoByType

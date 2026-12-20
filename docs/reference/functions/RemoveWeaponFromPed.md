---
name: RemoveWeaponFromPed
kind: function
category: WEAPON
status: stable
confidence: verified
---

# RemoveWeaponFromPed

Takes a weapon away from a ped, in hand or stored.

```lua
RemoveWeaponFromPed(ped: Ped, weapon: Hash): void
```

## Parameters

- `ped` (Ped): The ped.
- `weapon` (Hash): The weapon, its weaponspec_ name or hash.

## Returns

No return value.

## Notes

Client only. Done by the inventory of the game, a moment later. The ammunition stays. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
RemoveWeaponFromPed(PlayerPedId(), 'weaponspec_pistol_service_default')
```

See also: RemoveAllPedWeapons, GiveWeaponToPed, HasPedGotWeapon

---
name: SetPedInfiniteAmmo
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetPedInfiniteAmmo

Toggles unlimited ammunition for one weapon carried by the ped.

```lua
SetPedInfiniteAmmo(ped: Ped, enabled: boolean, weaponHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetPedInfiniteAmmo(PlayerPedId(), true, GetPedCurrentHeldWeapon(PlayerPedId()))
```

See also: SetPedInfiniteAmmoAllWeapons, SetPedInfiniteAmmoClip

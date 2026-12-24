---
name: GetPedInfiniteAmmo
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetPedInfiniteAmmo

Checks whether this ped has unlimited ammunition for the weapon.

```lua
GetPedInfiniteAmmo(ped: Ped, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `weaponHash` (Hash): Hash of the weapon to check.

## Returns

Checks whether this ped has unlimited ammunition for the weapon.

## Notes

Client only. Checked in game on 21/12/2026: true after SetPedInfiniteAmmo, false before.

## Example

```lua
print(GetPedInfiniteAmmo(PlayerPedId(), 'weaponspec_pistol_service_default'))
```

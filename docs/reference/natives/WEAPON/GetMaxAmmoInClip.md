---
name: GetMaxAmmoInClip
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetMaxAmmoInClip

Returns the weapon's magazine capacity in rounds.

```lua
GetMaxAmmoInClip(ped: Ped, weaponHash: Hash): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.

## Returns

The weapon's magazine capacity in rounds.

## Notes

Client only. Use GetPedAmmoByType for reserve ammunition.

## Example

```lua
local ped = PlayerPedId()
local weapon = GetPedCurrentHeldWeapon(ped)
if weapon ~= 0 then print(GetMaxAmmoInClip(ped, weapon)) end
```

See also: GetPedCurrentHeldWeapon, GetPedAmmoByType

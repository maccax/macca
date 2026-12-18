---
name: GetPedAmmoTypeFromWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetPedAmmoTypeFromWeapon

Returns the ammunition type hash for this weapon on this ped.

```lua
GetPedAmmoTypeFromWeapon(ped: Ped, weaponHash: Hash): Hash
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.

## Returns

The ammunition type hash for this weapon on this ped.

## Notes

Client only.

## Example

```lua
local ped = PlayerPedId()
local weapon = GetPedCurrentHeldWeapon(ped)
if weapon ~= 0 then print(GetPedAmmoTypeFromWeapon(ped, weapon)) end
```

See also: GetPedAmmoByType, GetMaxAmmoInClip

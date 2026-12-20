---
name: SetPedAmmoByType
kind: native
category: WEAPON
status: stable
confidence: verified
---

# SetPedAmmoByType

Sets the ped's reserve for a single ammunition type.

```lua
SetPedAmmoByType(ped: Ped, ammoType: Hash, amount: integer, reasonHash: Hash?): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `ammoType` (Hash): Ammunition type name or hash. Obtain it with GetPedAmmoTypeFromWeapon.
- `amount` (integer): Number of reserve rounds to set. Use a nonnegative whole count.
- `reasonHash` (Hash): Optional. Why the count changes. The game raises it only with SET_AMOUNT and lowers it only with USED, DROPPED or GIVEN; with any other it does nothing. Left out: the one that fits.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local ped = PlayerPedId()
local ammo = GetPedAmmoTypeFromWeapon(ped, GetPedCurrentHeldWeapon(ped))
if ammo ~= 0 then SetPedAmmoByType(ped, ammo, 30) end
```

See also: GetPedCurrentHeldWeapon, GetPedAmmoByType

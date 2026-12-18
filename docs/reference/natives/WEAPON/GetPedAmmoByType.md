---
name: GetPedAmmoByType
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetPedAmmoByType

Returns the number of reserve rounds of the requested ammunition type.

```lua
GetPedAmmoByType(ped: Ped, ammoType: Hash): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `ammoType` (Hash): Ammunition type name or hash. Obtain it with GetPedAmmoTypeFromWeapon.

## Returns

The number of reserve rounds of the requested ammunition type.

## Notes

Client only.

## Example

```lua
print(GetPedAmmoByType(PlayerPedId(), GetPedAmmoTypeFromWeapon(PlayerPedId(), GetPedCurrentHeldWeapon(PlayerPedId()))))
```

See also: SetPedAmmoByType, GetPedAmmoTypeFromWeapon

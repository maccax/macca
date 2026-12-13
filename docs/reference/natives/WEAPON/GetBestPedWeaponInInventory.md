---
name: GetBestPedWeaponInInventory
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetBestPedWeaponInInventory

Writes the inventory identifier of the highest-ranked eligible weapon.

```lua
GetBestPedWeaponInInventory(ped: Ped, ignoreEmptyAmmo: boolean, outGuid: out<WeaponGuid>, selectionMode: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `ignoreEmptyAmmo` (boolean): true allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
- `outGuid` (out<WeaponGuid>): Writable space for an inventory instance identifier made of four consecutive 32-bit words.
- `selectionMode` (boolean): Selects inventory search mode 1 when true and mode 2 when false. Its effect on the search order is unconfirmed.

## Returns

No return value.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call. If selection fails, the output is left untouched.

## Example

```lua
-- GetBestPedWeaponInInventory requires typed storage for outGuid.
```

See also: GetBestPedWeapon, GetBestPedWeaponInGroup, GetBestPedShortarmGuid

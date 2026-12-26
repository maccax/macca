---
name: GetBestPedWeaponInInventory
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetBestPedWeaponInInventory

Writes the inventory identifier of the highest-ranked eligible weapon.

```lua
GetBestPedWeaponInInventory(ped: Ped, ignoreEmptyAmmo: boolean, selectionMode: boolean): bytes[16]
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `ignoreEmptyAmmo` (boolean): True allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
- `selectionMode` (boolean): Selects inventory search mode 1 when true and mode 2 when false. Its effect on the search order is not confirmed yet.

## Returns

- `outGuid` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. If selection fails, the output is left untouched. Checked in game on 19/12/2026: the item id of the weapon, 16 bytes, to pass to the natives that take a guid.

## Example

```lua
local outGuid = GetBestPedWeaponInInventory(PlayerPedId(), true, true)
print(outGuid)
```

See also: GetBestPedWeapon, GetBestPedWeaponInGroup, GetBestPedShortarmGuid

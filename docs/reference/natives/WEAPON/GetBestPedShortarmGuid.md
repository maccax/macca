---
name: GetBestPedShortarmGuid
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetBestPedShortarmGuid

Writes the inventory identifier of the selected sidearm.

```lua
GetBestPedShortarmGuid(ped: Ped, ignoreEmptyAmmo: boolean, selectionMode: boolean): bytes[16]
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `ignoreEmptyAmmo` (boolean): True allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
- `selectionMode` (boolean): Selects inventory search mode 1 when true and mode 2 when false. Its effect on the search order is not confirmed yet.

## Returns

- `outGuid` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. If selection fails, the output is left untouched. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local outGuid = GetBestPedShortarmGuid(PlayerPedId(), true, true)
print(outGuid)
```

See also: GetBestPedWeapon, GetBestPedWeaponInGroup, GetBestPedWeaponInInventory

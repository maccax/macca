---
name: GetCurrentPedWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetCurrentPedWeapon

Reads the weapon definition from a character's equipment slot.

```lua
GetCurrentPedWeapon(ped: Ped, handSlot: integer, alternate: boolean): (boolean, Hash)
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `handSlot` (integer): Weapon slot. Use 0 for the primary slot. Both 0 and 1 are in use. Other mapped indices in the first 18 slots are 2, 3, 9 and 10.
- `alternate` (boolean): False reads the primary record at this slot. true selects its alternate record.

## Returns

- `found` (boolean): Slot lookup result. In alternate mode it can be false even when the output hash was written.
- `outWeapon` (Hash): Selected weapon hash.

## Notes

Client only. Slots 0 and 1 are in use with both settings of the alternate flag. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outWeapon = GetCurrentPedWeapon(PlayerPedId(), 0, true)
print(found, outWeapon)
```

See also: GetPedCurrentHeldWeapon, GetCurrentPedWeaponEntityIndex, GetPedWeaponGuidAtAttachPoint

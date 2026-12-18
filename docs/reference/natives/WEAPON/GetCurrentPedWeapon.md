---
name: GetCurrentPedWeapon
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetCurrentPedWeapon

Reads the weapon definition from a character's equipment slot.

```lua
GetCurrentPedWeapon(ped: Ped, outWeapon: out<Hash>, handSlot: integer, alternate: boolean): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `outWeapon` (out<Hash>): Writable 32-bit destination for the weapon definition hash.
- `handSlot` (integer): Weapon slot. Use 0 for the primary slot. Both 0 and 1 are in use. Other mapped indices in the first 18 slots are 2, 3, 9 and 10.
- `alternate` (boolean): false reads the primary record at this slot. true selects its alternate record.

## Returns

Slot lookup result. In alternate mode it can be false even when the output hash was written.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call. Slots 0 and 1 are in use with both settings of the alternate flag.

## Example

```lua
-- GetCurrentPedWeapon requires typed storage for outWeapon.
```

See also: GetPedCurrentHeldWeapon, GetCurrentPedWeaponEntityIndex, GetPedWeaponGuidAtAttachPoint

---
name: GetPedWeaponGuidAtAttachPoint
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetPedWeaponGuidAtAttachPoint

Finds the inventory instance occupying an attachment point.

```lua
GetPedWeaponGuidAtAttachPoint(ped: Ped, outGuid: out<WeaponGuid>, attachPoint: integer, alternate: boolean): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `outGuid` (out<WeaponGuid>): Writable space for an inventory instance identifier made of four consecutive 32-bit words.
- `attachPoint` (integer): Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
- `alternate` (boolean): false reads the primary record at this slot. true selects its alternate record.

## Returns

true when a complete instance identifier was written.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetPedWeaponGuidAtAttachPoint requires typed storage for outGuid.
```

See also: GetPedCurrentHeldWeapon, GetCurrentPedWeapon, GetCurrentPedWeaponEntityIndex

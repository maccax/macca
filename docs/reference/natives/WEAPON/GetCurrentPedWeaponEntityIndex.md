---
name: GetCurrentPedWeaponEntityIndex
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# GetCurrentPedWeaponEntityIndex

Finds the world object for the weapon in an equipped slot.

```lua
GetCurrentPedWeaponEntityIndex(ped: Ped, handSlot: integer): Entity
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `handSlot` (integer): Weapon slot. Use 0 for the primary slot. Both 0 and 1 are in use. Other mapped indices in the first 18 slots are 2, 3, 9 and 10.

## Returns

Weapon object handle, or 0 when no object is available.

## Notes

Client only.

See also: GetPedCurrentHeldWeapon, GetCurrentPedWeapon, GetPedWeaponGuidAtAttachPoint

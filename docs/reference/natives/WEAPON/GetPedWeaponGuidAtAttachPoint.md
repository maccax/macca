---
name: GetPedWeaponGuidAtAttachPoint
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetPedWeaponGuidAtAttachPoint

Finds the inventory instance occupying an attachment point.

```lua
GetPedWeaponGuidAtAttachPoint(ped: Ped, attachPoint: integer, alternate: boolean): (boolean, bytes[16])
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `attachPoint` (integer): Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
- `alternate` (boolean): False reads the primary record at this slot. true selects its alternate record.

## Returns

- `found` (boolean): True when a complete instance identifier was written.
- `outGuid` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outGuid = GetPedWeaponGuidAtAttachPoint(PlayerPedId(), 0, true)
print(found, outGuid)
```

See also: GetPedCurrentHeldWeapon, GetCurrentPedWeapon, GetCurrentPedWeaponEntityIndex

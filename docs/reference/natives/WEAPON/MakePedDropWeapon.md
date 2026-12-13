---
name: MakePedDropWeapon
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# MakePedDropWeapon

Drops the weapon from the selected attachment point and retrieves its world object.

```lua
MakePedDropWeapon(ped: Ped, dropOption: boolean, attachPoint: integer, updatePrimary: boolean, processObject: boolean): Entity
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `dropOption` (boolean): Sets an option on creation of the dropped object. true is the observed setting. Its effect on the object is unconfirmed.
- `attachPoint` (integer): Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
- `updatePrimary` (boolean): Requests an additional equipment update after a successful drop from slot 0. false is observed.
- `processObject` (boolean): Applies additional processing to the created world object. false is observed. The visible difference is unconfirmed.

## Returns

Dropped weapon object handle, or 0 when no object was created.

## Notes

Experimental client call. An observed profile uses true, 0, false, false after the character.

See also: SetAllowAnyWeaponDrop, SetPedDropsInventoryWeapon, SetPedDropsWeaponsWhenDead

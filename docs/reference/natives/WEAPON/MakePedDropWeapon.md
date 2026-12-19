---
name: MakePedDropWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# MakePedDropWeapon

Drops the weapon from the selected attachment point and retrieves its world object.

```lua
MakePedDropWeapon(ped: Ped, dropOption: boolean = true, attachPoint: integer = 0, updatePrimary: boolean = false, processObject: boolean = false): Entity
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

Client only. An observed profile uses true, 0, false, false after the character. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(MakePedDropWeapon(PlayerPedId()))
```

See also: SetAllowAnyWeaponDrop, SetPedDropsInventoryWeapon, SetPedDropsWeaponsWhenDead

---
name: MakePedDropWeaponByGuid
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# MakePedDropWeaponByGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Makes a ped drop the specified inventory weapon and returns the associated object.

```lua
MakePedDropWeaponByGuid(ped: Ped, guid: bytes[16], dropOption: boolean, processObject: boolean): Entity
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `guid` (bytes[16]): Inventory ID in four 32-bit words.
- `dropOption` (boolean): Drop option shared by both variants.
- `processObject` (boolean): Requests extra processing of the dropped object.

## Returns

Makes a ped drop the specified inventory weapon and returns the associated object.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
MakePedDropWeaponByGuid(ped, guid, dropOption, processObject)
```

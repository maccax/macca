---
name: InventoryEquipItemWithGuid
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryEquipItemWithGuid

Requests a change to the equipped state of an inventory instance.

```lua
InventoryEquipItemWithGuid(inventoryId: integer, itemGuid: in<ItemGuid>, equipped: boolean, reasonHash: Hash): integer
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemGuid` (in<ItemGuid>): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.
- `equipped` (boolean): Desired equipment state, true to equip and false to unequip.
- `reasonHash` (Hash): Reason or context key supplied to the equip transaction. The key 0xE4DF46D5 corresponds to default. Observed literals include 0xE4DF46D5 (default), equip (0xC2BB4AFA).

## Returns

Inventory transaction result code. The full set of codes is unresolved.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryEquipItemWithGuid requires a typed game binding.
-- Inventory transaction result code. The full set of codes is unresolved.
```

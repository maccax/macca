---
name: InventoryEquipItemWithGuid
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryEquipItemWithGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a change to the equipped state of an inventory instance.

```lua
InventoryEquipItemWithGuid(inventoryId: integer, itemGuid: bytes[16], equipped: boolean, reasonHash: Hash): integer
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `itemGuid` (bytes[16]): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.
- `equipped` (boolean): Desired equipment state, true to equip and false to unequip.
- `reasonHash` (Hash): Reason or context key supplied to the equip transaction. The key 0xE4DF46D5 corresponds to default.

## Returns

Inventory transaction result code. The complete list of codes is not known yet.

## Notes

Client only. Tried in game on 23/12/2026: 0 when the item is already in this state. The state it changes is not what makes a weapon carried: the weapon at the belt stays there.

---
name: InventoryGetInventoryItem
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# InventoryGetInventoryItem

Reads an inventory instance by its unique identifier.

```lua
InventoryGetInventoryItem(inventoryId: integer, itemGuid: bytes[16]): (boolean, bytes[64])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `itemGuid` (bytes[16]): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

Client only. The record: its GUID in the first 16 bytes, the hash of the item at 16, the number of its children at 56. Seen in game on 20/12/2026.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
local found, item = InventoryGetInventoryItem(inventory, GetInventoryRootItemGuid(inventory))
```

See also: InventoryGetItemFromCollectionIndex, InventoryGetChildrenInSlotCount, InventoryGetFullInventoryItemData

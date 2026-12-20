---
name: InventoryGetInventoryItemChild
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# InventoryGetInventoryItemChild

Reads a direct child of an inventory instance by index.

```lua
InventoryGetInventoryItemChild(inventoryId: integer, parentGuid: bytes[16], childIndex: integer): (boolean, bytes[64])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `parentGuid` (bytes[16]): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `childIndex` (integer): Zero-based index in the parent's complete list of direct children.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

Client only. The record: its GUID in the first 16 bytes, the hash of the item at 16, the number of its children at 56. Seen in game on 20/12/2026.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
local found, item = InventoryGetInventoryItemChild(inventory, GetInventoryRootItemGuid(inventory), 0)
```

See also: InventoryGetGuidFromItemId, InventoryGetInventoryItemCountWithGuid, InventoryGetInventoryItemEquippedInSlot

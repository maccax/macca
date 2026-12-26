---
name: GetInventoryItemCountFromTransactionView
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryItemCountFromTransactionView

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the quantity of one item from the transaction view, or else the quantity of its stack when there is one.

```lua
GetInventoryItemCountFromTransactionView(inventoryId: uint32, itemGuid: bytes[16], excludeExpired: boolean): int64
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `itemGuid` (bytes[16]): Full 16-byte item instance ID.
- `excludeExpired` (boolean): True applies the exclusion filter used by the direct count.

## Returns

Reads an item instance count from the transaction view. Falls back to the stored stack count if available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
-- itemGuid: full 16-byte item instance ID
print(GetInventoryItemCountFromTransactionView(inventoryId, itemGuid, true))
```

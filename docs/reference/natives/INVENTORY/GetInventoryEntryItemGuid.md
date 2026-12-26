---
name: GetInventoryEntryItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryEntryItemGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the item instance ID stored in the entry. A missing entry returns sixteen zero bytes.

```lua
GetInventoryEntryItemGuid(inventoryId: uint32, entryKey: integer): bytes[16]
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `entryKey` (integer): Entry key within this inventory.

## Returns

Reads the item instance ID stored in the entry. A missing entry returns sixteen zero bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
-- entryKey: entry key within this inventory
print(GetInventoryEntryItemGuid(inventoryId, entryKey))
```

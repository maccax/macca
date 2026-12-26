---
name: DoesInventoryEntryMatchType
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# DoesInventoryEntryMatchType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the inventory entry has the requested type. A missing entry returns false.

```lua
DoesInventoryEntryMatchType(inventoryId: uint32, entryKey: integer, typeKey: Hash): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `entryKey` (integer): Entry key within this inventory.
- `typeKey` (Hash): Expected type key, 0xA9CC1A47 for a parent with child entries.

## Returns

Checks whether the inventory entry has the requested type. A missing entry returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
-- entryKey: entry key within this inventory
-- typeKey: expected type key, 0xA9CC1A47 for a parent with child entries
print(DoesInventoryEntryMatchType(inventoryId, entryKey, typeKey))
```

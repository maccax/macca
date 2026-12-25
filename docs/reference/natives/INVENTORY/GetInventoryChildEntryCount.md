---
name: GetInventoryChildEntryCount
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryChildEntryCount

Counts child entries under an inventory parent. Returns zero for a missing or incompatible parent.

```lua
GetInventoryChildEntryCount(inventoryId: uint32, entryKey: integer): integer
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `entryKey` (integer): Entry key within this inventory.

## Returns

Counts child entries under an inventory parent. Returns zero for a missing or incompatible parent.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
-- entryKey: entry key within this inventory
print(GetInventoryChildEntryCount(inventoryId, entryKey))
```

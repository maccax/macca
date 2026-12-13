---
name: ItemDatabaseGetComponentItem
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetComponentItem

Reads the catalogue item at a position in a database collection.

```lua
ItemDatabaseGetComponentItem(databaseCollection: integer, collectionIndex: integer, outItemHash: out<Hash>): boolean
```

## Parameters

- `databaseCollection` (integer): Live catalogue collection handle, from 0 through 4. Inventory collections have a separate set of handles.
- `collectionIndex` (integer): Zero-based index below the size returned when the collection was created.
- `outItemHash` (out<Hash>): Writable 32-bit item key at the selected collection index.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetComponentItem requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseCreateItemCollection, ItemDatabaseReleaseItemCollection

---
name: ItemDatabaseGetComponentItem
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetComponentItem

Reads the catalogue item at a position in a database collection.

```lua
ItemDatabaseGetComponentItem(databaseCollection: integer, collectionIndex: integer): (boolean, Hash)
```

## Parameters

- `databaseCollection` (integer): Live catalogue collection handle, from 0 through 4. Inventory collections have a separate set of handles.
- `collectionIndex` (integer): Zero-based index below the size returned when the collection was created.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outItemHash` (Hash): Item key at the requested index.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outItemHash = ItemDatabaseGetComponentItem(0, 0)
print(success, outItemHash)
```

See also: ItemDatabaseCreateItemCollection, ItemDatabaseReleaseItemCollection

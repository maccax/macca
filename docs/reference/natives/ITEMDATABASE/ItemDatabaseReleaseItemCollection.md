---
name: ItemDatabaseReleaseItemCollection
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseReleaseItemCollection

Releases a catalogue item collection.

```lua
ItemDatabaseReleaseItemCollection(databaseCollection: integer): boolean
```

## Parameters

- `databaseCollection` (integer): Live catalogue collection handle, from 0 through 4. Inventory collections have a separate set of handles.

## Returns

True if a live collection was released. An inactive or out-of-range handle returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseReleaseItemCollection(0))
```

See also: ItemDatabaseCreateItemCollection, ItemDatabaseGetComponentItem

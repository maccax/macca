---
name: AddFilterToInventoryCollection
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# AddFilterToInventoryCollection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a filter to the collection and returns its index or -1 on failure.

```lua
AddFilterToInventoryCollection(collectionIndex: integer, collectionFilter: int64): integer
```

## Parameters

- `collectionIndex` (integer): Slot reserved for this collection, from 0 to 14.
- `collectionFilter` (int64): Managed reference to a compatible collection filter.

## Returns

Adds a filter to the collection and returns its index or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectionIndex: slot reserved for this collection, from 0 to 14
-- collectionFilter: managed reference to a compatible collection filter
print(AddFilterToInventoryCollection(collectionIndex, collectionFilter))
```

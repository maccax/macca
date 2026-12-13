---
name: DestroyItemSet
kind: native
category: ITEMSETS
status: experimental
confidence: verified
---

# DestroyItemSet

Destroys an item set and releases its handle.

```lua
DestroyItemSet(itemSet: integer): void
```

## Parameters

- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

No return value.

## Notes

Client only.

See also: CreateItemSet, GetIndexedItemInItemSet, IsItemSetValid

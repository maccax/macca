---
name: ClearItemSet
kind: native
category: ITEMSETS
status: experimental
confidence: strong
---

# ClearItemSet

Empties an item set while retaining its handle.

```lua
ClearItemSet(itemSet: integer): void
```

## Parameters

- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

No return value.

## Notes

Client only.

See also: GetItemSetSize, IsItemSetValid, GetIndexedItemInItemSet

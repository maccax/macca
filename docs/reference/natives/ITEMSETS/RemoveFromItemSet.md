---
name: RemoveFromItemSet
kind: native
category: ITEMSETS
status: experimental
confidence: strong
---

# RemoveFromItemSet

Removes a member from an item set.

```lua
RemoveFromItemSet(itemHandle: integer, itemSet: integer): void
```

## Parameters

- `itemHandle` (integer): Member reference as returned by GetIndexedItemInItemSet.
- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

No return value.

## Notes

Client only.

See also: ClearItemSet, GetItemSetSize, IsItemSetValid

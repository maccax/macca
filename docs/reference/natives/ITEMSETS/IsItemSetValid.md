---
name: IsItemSetValid
kind: native
category: ITEMSETS
status: experimental
confidence: verified
---

# IsItemSetValid

Checks whether an item-set handle still resolves.

```lua
IsItemSetValid(itemSet: integer): boolean
```

## Parameters

- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

True if the handle resolves to a live item set.

## Notes

Client only.

See also: GetItemSetSize, GetIndexedItemInItemSet, CreateItemSet

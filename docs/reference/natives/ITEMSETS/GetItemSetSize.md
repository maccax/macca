---
name: GetItemSetSize
kind: native
category: ITEMSETS
status: experimental
confidence: verified
---

# GetItemSetSize

Counts the members of an item set.

```lua
GetItemSetSize(itemSet: integer): integer
```

## Parameters

- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

Current number of entries, or zero for an invalid set. The cleanup mode can remove expired entries first.

## Notes

Client only.

See also: IsItemSetValid, GetIndexedItemInItemSet, CreateItemSet

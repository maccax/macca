---
name: GetIndexedItemInItemSet
kind: native
category: ITEMSETS
status: experimental
confidence: verified
---

# GetIndexedItemInItemSet

Looks up a member by its position in an item set.

```lua
GetIndexedItemInItemSet(memberIndex: integer, itemSet: integer): integer
```

## Parameters

- `memberIndex` (integer): Zero-based member index, smaller than GetItemSetSize(itemSet). Observed literals include 0.
- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

The member reference, or 0 for an invalid set, an out-of-range index or an empty entry.

## Notes

Client only.

See also: IsItemSetValid, CreateItemSet, GetItemSetSize

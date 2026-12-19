---
name: IsItemSetValid
kind: native
category: ITEMSETS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsItemSetValid(0))
```

See also: GetItemSetSize, GetIndexedItemInItemSet, CreateItemSet

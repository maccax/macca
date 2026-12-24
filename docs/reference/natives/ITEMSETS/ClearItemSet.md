---
name: ClearItemSet
kind: native
category: ITEMSETS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local set = CreateItemSet(true)
ClearItemSet(set)
```

See also: GetItemSetSize, IsItemSetValid, GetIndexedItemInItemSet

---
name: RemoveFromItemSet
kind: native
category: ITEMSETS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local set = CreateItemSet(true)
RemoveFromItemSet(0, set)
```

See also: ClearItemSet, GetItemSetSize, IsItemSetValid

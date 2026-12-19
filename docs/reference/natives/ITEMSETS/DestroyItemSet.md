---
name: DestroyItemSet
kind: native
category: ITEMSETS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DestroyItemSet(0)
```

See also: CreateItemSet, GetIndexedItemInItemSet, IsItemSetValid

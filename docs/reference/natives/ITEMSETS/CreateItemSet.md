---
name: CreateItemSet
kind: native
category: ITEMSETS
status: stable
confidence: verified
---

# CreateItemSet

Creates an empty item set for collecting search results.

```lua
CreateItemSet(cleanInvalid: boolean): integer
```

## Parameters

- `cleanInvalid` (boolean): When true, counting the set compacts entries whose references have expired. Both modes are used.

## Returns

A new item-set handle. Check it with IsItemSetValid and release it with DestroyItemSet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateItemSet(true))
```

See also: DestroyItemSet, GetIndexedItemInItemSet, IsItemSetValid

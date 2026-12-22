---
name: GetIndexedItemInItemSet
kind: native
category: ITEMSETS
status: stable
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

Client only. Seen in game on 22/12/2026: the first member is number 0.

## Example

```lua
local function objectsNear(at, radius)
    local set, found = CreateItemSet(true), {}
    GetEntitiesNearPoint(at, radius, set, 3)
    for i = 0, GetItemSetSize(set) - 1 do
        found[#found + 1] = GetObjectFromIndexedItem(GetIndexedItemInItemSet(i, set))
    end
    DestroyItemSet(set)
    return found
end
print(#objectsNear(GetEntityCoords(PlayerPedId()), 20.0))
```

See also: IsItemSetValid, CreateItemSet, GetItemSetSize

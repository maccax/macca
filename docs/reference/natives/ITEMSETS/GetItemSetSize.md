---
name: GetItemSetSize
kind: native
category: ITEMSETS
status: stable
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

Client only. Seen in game on 22/12/2026.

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

See also: IsItemSetValid, GetIndexedItemInItemSet, CreateItemSet

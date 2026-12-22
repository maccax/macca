---
name: CreateItemSet
kind: native
category: ITEMSETS
status: stable
confidence: verified
---

# CreateItemSet

Creates an empty set, that a search fills.

```lua
CreateItemSet(cleanInvalid: boolean): integer
```

## Parameters

- `cleanInvalid` (boolean): When true, counting the set compacts entries whose references have expired. Both modes are used.

## Returns

A new item-set handle. Check it with IsItemSetValid and release it with DestroyItemSet.

## Notes

Client only. Seen in game on 22/12/2026. A resource that stops gives back the sets it left.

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

See also: GetEntitiesNearPoint, GetItemSetSize, GetIndexedItemInItemSet, DestroyItemSet, IsItemSetValid

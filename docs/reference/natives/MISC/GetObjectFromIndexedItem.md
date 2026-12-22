---
name: GetObjectFromIndexedItem
kind: native
category: MISC
status: stable
confidence: strong
---

# GetObjectFromIndexedItem

Returns the object a member of a set stands for.

```lua
GetObjectFromIndexedItem(item: integer): Entity
```

## Parameters

- `item` (integer): What GetIndexedItemInItemSet returns.

## Returns

The object, or 0 when the member is something else.

## Notes

Client only. Seen in game on 22/12/2026. The object keeps this number as long as it is there, even once the set is destroyed, and other searches give the same.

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

See also: GetEntitiesNearPoint, GetIndexedItemInItemSet, CreateItemSet, DestroyItemSet, GetPedFromIndexedItem, GetVehicleFromIndexedItem

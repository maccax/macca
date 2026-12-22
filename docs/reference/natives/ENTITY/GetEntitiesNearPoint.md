---
name: GetEntitiesNearPoint
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntitiesNearPoint

Finds the peds, the vehicles or the objects around a place, and puts them in a set.

```lua
GetEntitiesNearPoint(position: vector3, radius: number, itemSet: integer, entityClass: integer): integer
```

## Parameters

- `position` (vector3): The centre, in the world.
- `radius` (number): How far around it, in metres.
- `itemSet` (integer): The set that receives what is found, from CreateItemSet.
- `entityClass` (integer): What to look for: 1 the peds, 2 the vehicles, 3 the objects.

## Returns

How many were found, 256 at most.

## Notes

Client only. Seen in game on 22/12/2026: 114 objects within 20 metres in a street. An object of the decor is only good for the frame it was found in: on the next one, DoesEntityExist returns false. Read what you need at once, and search again later. Peds, vehicles and what a script created keep their number.

## Example

```lua
local at, set = GetEntityCoords(PlayerPedId()), CreateItemSet(true)
GetEntitiesNearPoint(at, 20.0, set, 3)
for i = 0, GetItemSetSize(set) - 1 do
    local object = GetObjectFromIndexedItem(GetIndexedItemInItemSet(i, set))
    print(object, GetEntityModel(object), #(GetEntityCoords(object) - at))
end
DestroyItemSet(set)
```

See also: CreateItemSet, GetItemSetSize, GetIndexedItemInItemSet, GetObjectFromIndexedItem, DestroyItemSet, GetClosestObjectOfType, GetEntitiesInVolume

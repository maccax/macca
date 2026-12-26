---
name: GetClosestObjectOfType
kind: native
category: OBJECT
status: stable
confidence: verified
---

# GetClosestObjectOfType

Finds the nearest object of a model that a script or the game created. Most of those the map placed are not seen.

```lua
GetClosestObjectOfType(position: vector3, radius: number, modelId: Model, scriptCheck: boolean): Object
```

## Parameters

- `position` (vector3): The centre, in the world.
- `radius` (number): How far around it, in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `scriptCheck` (boolean): Leave it at false.

## Returns

The nearest object of this model, or 0.

## Notes

Client only. Seen in game on 23/12/2026: it finds what a script created, and only 2 of the 164 models the map had placed around the player. For a cash machine, a door or any object of the map, search with GetEntitiesNearPoint and keep the model you want: the guide shows how, see Finding the objects of the decor.

## Example

```lua
local cup = CreateObject('prop_am_cup_paper_01a', GetEntityCoords(PlayerPedId()) + vector3(0.0, 1.0, 0.0), false, false, false)
print(GetClosestObjectOfType(GetEntityCoords(PlayerPedId()), 3.0, 'prop_am_cup_paper_01a', false) == cup)
```

See also: GetEntitiesNearPoint, DoesObjectOfTypeExistAtCoords, GetObjectFromIndexedItem, CreateObject

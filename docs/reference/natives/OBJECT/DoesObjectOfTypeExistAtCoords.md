---
name: DoesObjectOfTypeExistAtCoords
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoesObjectOfTypeExistAtCoords

Tells whether an object of a model is near a place, those of the map included.

```lua
DoesObjectOfTypeExistAtCoords(position: vector3, radius: number, modelId: Model, requireComponent: boolean): boolean
```

## Parameters

- `position` (vector3): The centre, in the world.
- `radius` (number): How far around it, in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `requireComponent` (boolean): Leave it at false: true leaves out a few objects.

## Returns

true when an object of this model is there.

## Notes

Client only. Seen in game on 23/12/2026: true for each of the 164 models the map had placed around the player, false for the same question 200 metres higher. To get the object itself, search with GetEntitiesNearPoint.

## Example

```lua
print(DoesObjectOfTypeExistAtCoords(GetEntityCoords(PlayerPedId()), 2.0, 'prop_am_atm_03a', false))
```

See also: GetEntitiesNearPoint, GetClosestObjectOfType

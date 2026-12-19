---
name: DoesObjectOfTypeExistAtCoords
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoesObjectOfTypeExistAtCoords

Tests whether an object of the requested model meets the search criteria near the point.

```lua
DoesObjectOfTypeExistAtCoords(position: vector3, radius: number, modelId: Model, requireComponent: boolean): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `requireComponent` (boolean): True adds a requirement for an additional object component. Its exact class is unconfirmed.

## Returns

True if an object of the requested model meets the search criteria near the point.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesObjectOfTypeExistAtCoords(GetEntityCoords(PlayerPedId()), 1.0, 'akane', true))
```

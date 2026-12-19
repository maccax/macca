---
name: DoesVehicleRecipeMatchModel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# DoesVehicleRecipeMatchModel

Checks that the recipe is active and matches the supplied model.

```lua
DoesVehicleRecipeMatchModel(modelId: Model, recipeHash: Hash): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `recipeHash` (Hash): Key of the recipe to check.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesVehicleRecipeMatchModel('akane', recipeHash))
```

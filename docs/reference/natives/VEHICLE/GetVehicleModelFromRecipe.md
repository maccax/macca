---
name: GetVehicleModelFromRecipe
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleModelFromRecipe

Returns the model for a vehicle recipe, or zero for an unknown recipe.

```lua
GetVehicleModelFromRecipe(recipeHash: Hash): Model
```

## Parameters

- `recipeHash` (Hash): Configuration recipe hash.

## Returns

The vehicle model specified by the recipe, or 0 for an unknown recipe.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleModelFromRecipe(recipeHash))
```

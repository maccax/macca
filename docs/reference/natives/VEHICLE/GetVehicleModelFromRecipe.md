---
name: GetVehicleModelFromRecipe
kind: native
category: VEHICLE
status: experimental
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

Returns the model for a vehicle recipe, or zero for an unknown recipe.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recipeHash: configuration recipe hash
print(GetVehicleModelFromRecipe(recipeHash))
```

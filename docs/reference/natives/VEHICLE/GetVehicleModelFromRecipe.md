---
name: GetVehicleModelFromRecipe
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehicleModelFromRecipe

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

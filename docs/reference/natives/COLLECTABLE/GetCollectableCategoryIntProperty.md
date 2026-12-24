---
name: GetCollectableCategoryIntProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryIntProperty

Reads a whole number of a collectable, by category and subcategory.

```lua
GetCollectableCategoryIntProperty(category: integer, subcategory: integer, property: integer): (boolean, integer)
```

## Parameters

- `category` (integer): Collectable category.
- `subcategory` (integer): Collectable subcategory.
- `property` (integer): Property key.

## Returns

- `found` (boolean): True when the game found it.
- `value` (integer): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableCategoryIntProperty(0, 0, 0)
print(found, value)
```

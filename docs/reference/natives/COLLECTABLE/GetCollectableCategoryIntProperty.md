---
name: GetCollectableCategoryIntProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryIntProperty

Looks up a collectable property by category and subcategory. If present, writes four bytes and returns true.

```lua
GetCollectableCategoryIntProperty(category: integer, subcategory: integer, property: integer): (boolean, integer)
```

## Parameters

- `category` (integer): Collectable category.
- `subcategory` (integer): Collectable subcategory.
- `property` (integer): Property key.

## Returns

- `result` (boolean): result
- `result` (integer): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableCategoryIntProperty(0, 0, 0)
print(result, result)
```

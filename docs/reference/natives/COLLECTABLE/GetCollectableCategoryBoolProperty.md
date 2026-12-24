---
name: GetCollectableCategoryBoolProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryBoolProperty

Reads a true or false property of a collectable, by category and subcategory.

```lua
GetCollectableCategoryBoolProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, boolean)
```

## Parameters

- `category` (Hash): Collectable category.
- `subcategory` (Hash): Collectable subcategory.
- `property` (Hash): Property key to look up.

## Returns

- `found` (boolean): True when the game found it.
- `value` (boolean): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableCategoryBoolProperty(category, subcategory, property)
print(found, value)
```

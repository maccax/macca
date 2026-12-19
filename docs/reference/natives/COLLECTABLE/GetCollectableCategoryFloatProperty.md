---
name: GetCollectableCategoryFloatProperty
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# GetCollectableCategoryFloatProperty

Reads a floating-point property selected by three codes into caller-owned storage. Returns lookup success.

```lua
GetCollectableCategoryFloatProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, number)
```

## Parameters

- `category` (Hash): Collectable category.
- `subcategory` (Hash): Collectable subcategory.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (number): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableCategoryFloatProperty(category, subcategory, property)
print(result, result)
```

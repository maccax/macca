---
name: GetCollectableCategoryPropertyCount
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryPropertyCount

Reads the number of indexed values in a category property.

```lua
GetCollectableCategoryPropertyCount(category: Hash, subcategory: Hash, property: Hash): (boolean, uint32)
```

## Parameters

- `category` (Hash): Collectable category key.
- `subcategory` (Hash): Subcategory key, zero for the top level.
- `property` (Hash): Key of the property to read.

## Returns

- `result` (boolean): Reads the number of indexed values in a category property.
- `countOut` (uint32): Element count on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, countOut = GetCollectableCategoryPropertyCount(category, subcategory, property)
print(result, countOut)
```

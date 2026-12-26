---
name: GetCollectableCategoryNumericProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryNumericProperty

Reads a 32-bit numeric category property. Signedness is not confirmed yet.

```lua
GetCollectableCategoryNumericProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, uint32)
```

## Parameters

- `category` (Hash): Collectable category key.
- `subcategory` (Hash): Subcategory key, zero for the top level.
- `property` (Hash): Key of the property to read.

## Returns

- `result` (boolean): Reads a 32-bit numeric category property. Signedness is not confirmed yet.
- `wordOut` (uint32): Receives the raw 32-bit value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, wordOut = GetCollectableCategoryNumericProperty(category, subcategory, property)
print(result, wordOut)
```

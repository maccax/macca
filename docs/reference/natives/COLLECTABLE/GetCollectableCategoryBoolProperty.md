---
name: GetCollectableCategoryBoolProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryBoolProperty

Looks up three codes and writes a one-byte property when the record is found. The boolean reports lookup success.

```lua
GetCollectableCategoryBoolProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, boolean)
```

## Parameters

- `category` (Hash): Collectable category.
- `subcategory` (Hash): Collectable subcategory.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (boolean): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableCategoryBoolProperty(category, subcategory, property)
print(result, result)
```

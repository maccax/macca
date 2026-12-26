---
name: GetCollectableCategoryPropertyRawValue
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryPropertyRawValue

Copies eight raw bytes from a category property. Returns false without changing the output when the property is missing.

```lua
GetCollectableCategoryPropertyRawValue(category: Hash, subcategory: Hash, property: Hash): (boolean, int64)
```

## Parameters

- `category` (Hash): Collectable category hash.
- `subcategory` (Hash): Requested subcategory hash.
- `property` (Hash): Key of a property defined on the target record.

## Returns

- `result` (boolean): Copies eight raw bytes from a category property. Returns false without changing the output when the property is missing.
- `longOut` (int64): Receives eight bytes on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, longOut = GetCollectableCategoryPropertyRawValue(category, subcategory, property)
print(result, longOut)
```

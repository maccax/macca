---
name: GetCollectableCategoryHashProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryHashProperty

Looks up a key stored in a category property.

```lua
GetCollectableCategoryHashProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, Hash)
```

## Parameters

- `category` (Hash): Collectable category key.
- `subcategory` (Hash): Subcategory key, zero for the top level.
- `property` (Hash): Key of the property to read.

## Returns

- `result` (boolean): Looks up a key stored in a category property.
- `hashOut` (Hash): Receives the key on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, hashOut = GetCollectableCategoryHashProperty(category, subcategory, property)
print(result, hashOut)
```

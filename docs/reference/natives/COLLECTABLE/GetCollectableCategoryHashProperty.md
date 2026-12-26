---
name: GetCollectableCategoryHashProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableCategoryHashProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- category: collectable category key
-- subcategory: subcategory key, zero for the top level
-- property: key of the property to read
print(GetCollectableCategoryHashProperty(category, subcategory, property))
```

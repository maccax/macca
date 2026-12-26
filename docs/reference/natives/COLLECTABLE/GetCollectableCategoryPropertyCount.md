---
name: GetCollectableCategoryPropertyCount
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableCategoryPropertyCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- category: collectable category key
-- subcategory: subcategory key, zero for the top level
-- property: key of the property to read
print(GetCollectableCategoryPropertyCount(category, subcategory, property))
```

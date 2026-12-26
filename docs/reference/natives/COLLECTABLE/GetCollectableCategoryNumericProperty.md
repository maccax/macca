---
name: GetCollectableCategoryNumericProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableCategoryNumericProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- category: collectable category key
-- subcategory: subcategory key, zero for the top level
-- property: key of the property to read
print(GetCollectableCategoryNumericProperty(category, subcategory, property))
```

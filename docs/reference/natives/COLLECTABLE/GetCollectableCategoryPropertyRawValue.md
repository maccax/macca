---
name: GetCollectableCategoryPropertyRawValue
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableCategoryPropertyRawValue

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
GetCollectableCategoryPropertyRawValue(category, subcategory, property)
```

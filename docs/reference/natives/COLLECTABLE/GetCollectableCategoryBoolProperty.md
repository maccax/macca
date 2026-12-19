---
name: GetCollectableCategoryBoolProperty
kind: native
category: COLLECTABLE
status: experimental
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

Experimental client call.

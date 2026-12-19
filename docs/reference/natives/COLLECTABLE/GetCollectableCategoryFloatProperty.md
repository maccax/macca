---
name: GetCollectableCategoryFloatProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# GetCollectableCategoryFloatProperty

Reads a floating-point property selected by three codes into caller-owned storage. Returns lookup success.

```lua
GetCollectableCategoryFloatProperty(category: Hash, subcategory: Hash, property: Hash): (boolean, number)
```

## Parameters

- `category` (Hash): Collectable category.
- `subcategory` (Hash): Collectable subcategory.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (number): result

## Notes

Experimental client call.

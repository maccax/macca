---
name: GetCollectableFloatProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# GetCollectableFloatProperty

Writes a floating-point collectable property only when the two-code lookup succeeds.

```lua
GetCollectableFloatProperty(itemKey: Hash, property: Hash): (boolean, number)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (number): result

## Notes

Experimental client call.

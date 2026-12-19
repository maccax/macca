---
name: GetCollectableBoolProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableBoolProperty

Writes a one-byte collectable property selected by two codes. The boolean is separate from the output byte.

```lua
GetCollectableBoolProperty(itemKey: Hash, property: Hash): (boolean, boolean)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (boolean): result

## Notes

Experimental client call.

---
name: SetObjectTintIndex
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# SetObjectTintIndex

Selects a tint variation supported by this object.

```lua
SetObjectTintIndex(object: Object, tintIndex: integer): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `tintIndex` (integer): Zero-based index in this model's tint variations. The upper limit depends on the model.

## Returns

No return value.

## Notes

Client only.

See also: DeleteObject

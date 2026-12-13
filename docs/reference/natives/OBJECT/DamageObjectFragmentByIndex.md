---
name: DamageObjectFragmentByIndex
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# DamageObjectFragmentByIndex

Applies damage to the indexed fragment of the object.

```lua
DamageObjectFragmentByIndex(object: Object, fragmentIndex: integer): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `fragmentIndex` (integer): Zero-based model fragment index, below the model's fragment count. 65535 is excluded.

## Returns

No return value.

## Notes

Experimental client call.

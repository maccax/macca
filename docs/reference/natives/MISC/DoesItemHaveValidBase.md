---
name: DoesItemHaveValidBase
kind: native
category: MISC
status: experimental
confidence: strong
---

# DoesItemHaveValidBase

Checks whether the indexed item resolves to a base object.

```lua
DoesItemHaveValidBase(item: integer): boolean
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

True if the indexed item resolves to a base object, otherwise false.

## Notes

Client only.

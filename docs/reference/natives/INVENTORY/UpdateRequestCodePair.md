---
name: UpdateRequestCodePair
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# UpdateRequestCodePair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates the second value of an existing pair. Returns true when a different value was written.

```lua
UpdateRequestCodePair(requestId: integer, codePair: int64): boolean
```

## Parameters

- `requestId` (integer): Active request token.
- `codePair` (int64): Lookup code in the low half and replacement value in the high half, both nonzero.

## Returns

True when a different value was written.

## Notes

Experimental client call.

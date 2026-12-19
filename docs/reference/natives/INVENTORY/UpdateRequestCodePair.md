---
name: UpdateRequestCodePair
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# UpdateRequestCodePair

Updates the second value of an existing pair. Returns true when a different value was written.

```lua
UpdateRequestCodePair(requestId: integer, codePair: int64): boolean
```

## Parameters

- `requestId` (integer): Active request token.
- `codePair` (int64): Lookup code in the low half and replacement value in the high half, both nonzero.

## Returns

Boolean. Checks a 64-bit identifier in a selected inventory.

## Notes

Experimental client call.

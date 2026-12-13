---
name: DoesStreamedTxdExist
kind: native
category: DRAW
status: experimental
confidence: strong
---

# DoesStreamedTxdExist

Checks whether a streamed texture dictionary exists.

```lua
DoesStreamedTxdExist(txdHash: int64): boolean
```

## Parameters

- `txdHash` (int64): 64-bit texture dictionary identifier. Preserve all bits when supplying it.

## Returns

True if a streamed texture dictionary exists.

## Notes

Use an exactly representable numeric value for each 64-bit identifier.

See also: HasStreamedTxdLoaded, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict

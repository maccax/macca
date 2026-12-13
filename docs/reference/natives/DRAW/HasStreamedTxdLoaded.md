---
name: HasStreamedTxdLoaded
kind: native
category: DRAW
status: experimental
confidence: strong
---

# HasStreamedTxdLoaded

Checks whether a streamed texture dictionary is loaded.

```lua
HasStreamedTxdLoaded(txdHash: int64): boolean
```

## Parameters

- `txdHash` (int64): 64-bit texture dictionary identifier. Preserve all bits when supplying it.

## Returns

True if a streamed texture dictionary is loaded.

## Notes

Use an exactly representable numeric value for each 64-bit identifier.

See also: DoesStreamedTxdExist, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict

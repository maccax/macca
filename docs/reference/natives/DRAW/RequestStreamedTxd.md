---
name: RequestStreamedTxd
kind: native
category: DRAW
status: experimental
confidence: strong
---

# RequestStreamedTxd

Requests a streamed texture dictionary. Check its loaded state before drawing.

```lua
RequestStreamedTxd(txdHash: int64): void
```

## Parameters

- `txdHash` (int64): 64-bit texture dictionary identifier. Preserve all bits when supplying it.

## Returns

No return value.

## Notes

Use an exactly representable numeric value for each 64-bit identifier.

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict

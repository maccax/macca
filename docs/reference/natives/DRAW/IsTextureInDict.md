---
name: IsTextureInDict
kind: native
category: DRAW
status: experimental
confidence: strong
---

# IsTextureInDict

Checks whether a texture is available in the specified dictionary.

```lua
IsTextureInDict(txdHash: int64, textureHash: uint32): boolean
```

## Parameters

- `txdHash` (int64): 64-bit texture dictionary identifier. Preserve all bits when supplying it.
- `textureHash` (uint32): Identifier of the texture within its dictionary. Preserve the declared bit width.

## Returns

True if a texture is available in the specified dictionary.

## Notes

Use an exactly representable numeric value for each 64-bit identifier.

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded

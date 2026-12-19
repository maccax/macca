---
name: IsTextureInDict
kind: native
category: DRAW
status: stable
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

Client only. Use an exactly representable numeric value for each 64-bit identifier. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTextureInDict(0, 0))
```

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded

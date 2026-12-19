---
name: HasStreamedTxdLoaded
kind: native
category: DRAW
status: stable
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

Client only. Use an exactly representable numeric value for each 64-bit identifier. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasStreamedTxdLoaded(0))
```

See also: DoesStreamedTxdExist, RequestStreamedTxd, SetStreamedTxdAsNoLongerNeeded, IsTextureInDict

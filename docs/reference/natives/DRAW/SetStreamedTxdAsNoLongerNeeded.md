---
name: SetStreamedTxdAsNoLongerNeeded
kind: native
category: DRAW
status: stable
confidence: strong
---

# SetStreamedTxdAsNoLongerNeeded

Releases the script's request for a streamed texture dictionary.

```lua
SetStreamedTxdAsNoLongerNeeded(txdHash: int64): void
```

## Parameters

- `txdHash` (int64): 64-bit texture dictionary identifier. Preserve all bits when supplying it.

## Returns

No return value.

## Notes

Client only. Use an exactly representable numeric value for each 64-bit identifier. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetStreamedTxdAsNoLongerNeeded(0)
```

See also: DoesStreamedTxdExist, HasStreamedTxdLoaded, RequestStreamedTxd, IsTextureInDict

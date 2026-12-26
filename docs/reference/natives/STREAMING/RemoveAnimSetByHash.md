---
name: RemoveAnimSetByHash
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RemoveAnimSetByHash

Releases the request for an animation set identified by hash.

```lua
RemoveAnimSetByHash(animSet: Hash): void
```

## Parameters

- `animSet` (Hash): Animation set hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAnimSetByHash(animSet)
```

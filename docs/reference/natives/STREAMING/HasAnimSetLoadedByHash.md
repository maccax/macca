---
name: HasAnimSetLoadedByHash
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# HasAnimSetLoadedByHash

Checks whether an animation set requested by hash is ready.

```lua
HasAnimSetLoadedByHash(animSet: Hash): boolean
```

## Parameters

- `animSet` (Hash): Animation set hash.

## Returns

Checks whether an animation set requested by hash is ready.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
HasAnimSetLoadedByHash(animSet)
```

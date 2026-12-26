---
name: HasAnimSetLoadedByHash
kind: native
category: STREAMING
status: stable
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

True if the animation set requested by hash is ready.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasAnimSetLoadedByHash(animSet))
```

---
name: HasAnimSetLoadedByHash
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# HasAnimSetLoadedByHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

---
name: RequestAnimSetByHash
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestAnimSetByHash

Requests an animation set by hash or renews the request.

```lua
RequestAnimSetByHash(animSet: Hash): void
```

## Parameters

- `animSet` (Hash): Animation set hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestAnimSetByHash(animSet)
```

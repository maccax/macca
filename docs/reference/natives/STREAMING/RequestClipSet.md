---
name: RequestClipSet
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestClipSet

Requests streaming of a movement clip set.

```lua
RequestClipSet(clipHash: Hash): void
```

## Parameters

- `clipHash` (Hash): Name key of a movement clip set.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestClipSet(clipHash)
```

See also: HasClipSetLoaded, RemoveClipSet

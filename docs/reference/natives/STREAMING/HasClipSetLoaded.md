---
name: HasClipSetLoaded
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# HasClipSetLoaded

Tests whether a movement clip set is resident.

```lua
HasClipSetLoaded(clipHash: Hash): boolean
```

## Parameters

- `clipHash` (Hash): Name key of a movement clip set.

## Returns

True if a movement clip set is resident, otherwise false.

## Notes

Client only.

See also: RequestClipSet, RemoveClipSet

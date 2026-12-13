---
name: RemoveClipSet
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# RemoveClipSet

Releases the script's streaming request for a clip set.

```lua
RemoveClipSet(clipHash: Hash): void
```

## Parameters

- `clipHash` (Hash): Name key of a movement clip set.

## Returns

No direct return value.

## Notes

Client only.

See also: HasClipSetLoaded, RequestClipSet

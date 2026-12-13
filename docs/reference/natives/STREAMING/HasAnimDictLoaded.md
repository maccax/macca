---
name: HasAnimDictLoaded
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# HasAnimDictLoaded

Tests whether the animation dictionary has finished streaming.

```lua
HasAnimDictLoaded(dictHash: Hash): boolean
```

## Parameters

- `dictHash` (Hash): Name key of an animation dictionary.

## Returns

True if the animation dictionary has finished streaming, otherwise false.

## Notes

Client only.

See also: RemoveAnimDict, RequestAnimDict, DoesAnimDictExist

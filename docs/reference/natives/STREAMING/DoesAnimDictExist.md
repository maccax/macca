---
name: DoesAnimDictExist
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# DoesAnimDictExist

Checks whether an animation dictionary is registered.

```lua
DoesAnimDictExist(dictHash: Hash): boolean
```

## Parameters

- `dictHash` (Hash): Name key of an animation dictionary.

## Returns

True if an animation dictionary is registered, otherwise false.

## Notes

Client only.

See also: HasAnimDictLoaded, RemoveAnimDict, RequestAnimDict

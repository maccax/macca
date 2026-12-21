---
name: HasAnimDictLoaded
kind: native
category: STREAMING
status: stable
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

Client only. Seen in game on 18/12/2026: gestures play once their dictionary is loaded.

## Example

```lua
local dict = 0x6CEC3DA5 -- a dictionary of standing gestures
RequestAnimDict(dict)
while not HasAnimDictLoaded(dict) do Wait(0) end
```

See also: RemoveAnimDict, RequestAnimDict, DoesAnimDictExist

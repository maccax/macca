---
name: RequestAnimDict
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestAnimDict

Requests asynchronous loading of an animation dictionary.

```lua
RequestAnimDict(dictHash: Hash): void
```

## Parameters

- `dictHash` (Hash): Name key of an animation dictionary.

## Returns

No direct return value.

## Notes

Client only. Seen in game on 18/12/2026: gestures play once their dictionary is loaded.

## Example

```lua
local dict = 0x6CEC3DA5 -- a dictionary of standing gestures
RequestAnimDict(dict)
while not HasAnimDictLoaded(dict) do Wait(0) end
```

See also: HasAnimDictLoaded, RemoveAnimDict, DoesAnimDictExist

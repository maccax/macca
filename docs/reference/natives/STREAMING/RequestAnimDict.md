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

No return value.

## Notes

Client only. Seen in game on 18/12/2026: gestures play once their dictionary is loaded. A name the game does not have is told once in the F8 console, with the line of the script; DoesAnimDictExist answers before.

## Example

```lua
local dict = 'gameplay@gestures@amb@jason@standing'
RequestAnimDict(dict)
while not HasAnimDictLoaded(dict) do Wait(0) end
```

See also: HasAnimDictLoaded, RemoveAnimDict, DoesAnimDictExist

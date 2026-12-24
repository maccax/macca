---
name: DoesAnimDictExist
kind: native
category: STREAMING
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesAnimDictExist('gameplay@gestures@amb@jason@standing')) -- true
```

See also: HasAnimDictLoaded, RemoveAnimDict, RequestAnimDict

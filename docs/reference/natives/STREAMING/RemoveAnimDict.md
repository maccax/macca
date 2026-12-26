---
name: RemoveAnimDict
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RemoveAnimDict

Releases a streaming request for the animation dictionary.

```lua
RemoveAnimDict(dictHash: Hash): void
```

## Parameters

- `dictHash` (Hash): Name key of an animation dictionary.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Another resource that asked for it keeps it. Macca releases what you got from it when your resource stops.

## Example

```lua
-- the game can forget these animations
RemoveAnimDict('gameplay@gestures@amb@jason@standing')
```

See also: HasAnimDictLoaded, RequestAnimDict, DoesAnimDictExist

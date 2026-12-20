---
name: RequestAnimSet
kind: function
category: STREAMING
status: stable
confidence: strong
---

# RequestAnimSet

Asks for a set of movement clips.

```lua
RequestAnimSet(name: string): void
```

## Parameters

- `name` (string): The name.

## Returns

No return value.

## Notes

Client only. The name is one of the game. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
RequestAnimSet('my_clipset')
```

See also: RequestClipSet, HasClipSetLoaded, RemoveClipSet

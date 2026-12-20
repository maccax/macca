---
name: HasAnimSetLoaded
kind: function
category: STREAMING
status: stable
confidence: strong
---

# HasAnimSetLoaded

Tells whether a set of movement clips is loaded.

```lua
HasAnimSetLoaded(name: string): boolean
```

## Parameters

- `name` (string): The name.

## Returns

true when it is loaded.

## Notes

Client only. The name is one of the game. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
HasAnimSetLoaded('my_clipset')
```

See also: RequestClipSet, HasClipSetLoaded, RemoveClipSet

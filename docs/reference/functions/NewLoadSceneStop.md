---
name: NewLoadSceneStop
kind: function
category: STREAMING
status: stable
confidence: strong
---

# NewLoadSceneStop

Ends the request of NewLoadSceneStart.

```lua
NewLoadSceneStop(): void
```

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
NewLoadSceneStop()
```

See also: LoadSceneStop

---
name: IsNewLoadSceneLoaded
kind: function
category: STREAMING
status: stable
confidence: strong
---

# IsNewLoadSceneLoaded

Tells whether the place asked for is loaded.

```lua
IsNewLoadSceneLoaded(): boolean
```

## Returns

true when the place is ready.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
while not IsNewLoadSceneLoaded() do Wait(0) end
```

See also: IsLoadSceneLoaded

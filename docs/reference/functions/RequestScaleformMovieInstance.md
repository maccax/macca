---
name: RequestScaleformMovieInstance
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# RequestScaleformMovieInstance

Asks for a new copy of a Scaleform movie.

```lua
RequestScaleformMovieInstance(name: string): integer
```

## Parameters

- `name` (string): The name of the movie.

## Returns

Its number.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
local movie = RequestScaleformMovieInstance('mp_big_message_freemode')
```

See also: RequestScaleformMovie

---
name: RequestScaleformMovieSkipRenderWhilePaused
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# RequestScaleformMovieSkipRenderWhilePaused

The same as RequestScaleformMovie.

```lua
RequestScaleformMovieSkipRenderWhilePaused(name: string): integer
```

## Parameters

- `name` (string): The name of the movie.

## Returns

Its number.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
local movie = RequestScaleformMovieSkipRenderWhilePaused('mp_big_message_freemode')
```

See also: RequestScaleformMovie

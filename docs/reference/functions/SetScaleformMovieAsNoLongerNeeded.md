---
name: SetScaleformMovieAsNoLongerNeeded
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# SetScaleformMovieAsNoLongerNeeded

Lets go of a movie.

```lua
SetScaleformMovieAsNoLongerNeeded(movie: integer): void
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetScaleformMovieAsNoLongerNeeded(movie)
```

See also: RequestScaleformMovie

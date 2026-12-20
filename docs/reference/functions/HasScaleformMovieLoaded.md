---
name: HasScaleformMovieLoaded
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# HasScaleformMovieLoaded

Tells whether a movie is ready.

```lua
HasScaleformMovieLoaded(movie: integer): boolean
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.

## Returns

true as soon as it is asked for.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
while not HasScaleformMovieLoaded(movie) do Wait(0) end
```

See also: RequestScaleformMovie

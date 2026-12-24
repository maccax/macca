---
name: StopBinkMovie
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# StopBinkMovie

Stops a movie of the game. Its number stays taken until ReleaseBinkMovie.

```lua
StopBinkMovie(movie: integer): void
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
-- client: this movie is over
local function over(movie)
    StopBinkMovie(movie)
    ReleaseBinkMovie(movie)
end
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, ReleaseBinkMovie

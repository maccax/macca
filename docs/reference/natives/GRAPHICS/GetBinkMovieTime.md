---
name: GetBinkMovieTime
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# GetBinkMovieTime

Says how far a movie of the game has played.

```lua
GetBinkMovieTime(movie: integer): number
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.

## Returns

The place, from 0.0, its beginning, to 100.0, its end, where it stays with its last image.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
-- client: is this movie over?
local function over(movie)
    return GetBinkMovieTime(movie) >= 99.0
end
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

---
name: GetBinkMovieState
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# GetBinkMovieState

Says where a movie of the game is.

```lua
GetBinkMovieState(movie: integer): integer
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.

## Returns

0: no movie. 1: loading. 2: ready, playing, or over.

## Notes

Client only. Tried in the game on 24/12/2026. A movie that is over stays at 2: its end is read with GetBinkMovieTime.

## Example

```lua
-- client: is it ready?
local movie = SetBinkMovie('TV/INFO_SWMP')
local ready = GetBinkMovieState(movie) == 2
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

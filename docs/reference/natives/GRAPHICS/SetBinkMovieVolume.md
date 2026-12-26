---
name: SetBinkMovieVolume
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetBinkMovieVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets how loud a movie of the game is.

```lua
SetBinkMovieVolume(movie: integer, volume: number): void
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.
- `volume` (number): From 0.0, silent, to 1.0, as it was recorded.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- client: without the sound
local function silent(movie)
    SetBinkMovieVolume(movie, 0.0)
end
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

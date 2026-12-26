---
name: SetBinkMovieVolume
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetBinkMovieVolume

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBinkMovieVolume(0, 1.0)
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

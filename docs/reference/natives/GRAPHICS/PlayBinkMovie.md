---
name: PlayBinkMovie
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# PlayBinkMovie

Plays a movie of the game. Until GetBinkMovieState gives 2, call it on every frame; then the movie goes on by itself.

```lua
PlayBinkMovie(movie: integer): void
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026. When the game slows down, the movie falls behind real time.

## Example

```lua
-- client: ten seconds of a sunset over the swamp, in the middle of the screen
CreateThread(function()
    local movie = SetBinkMovie('TV/INFO_SWMP')
    if movie == -1 then return end
    local start = GetGameTimer()
    while GetGameTimer() - start < 10000 do
        PlayBinkMovie(movie)
        if GetBinkMovieState(movie) == 2 then DrawRectRt(movie, 0.5, 0.42, 0.62, 0.62, 0.0, 255, 255, 255, 255) end
        Wait(0)
    end
    StopBinkMovie(movie)
    ReleaseBinkMovie(movie)
end)
```

See also: SetBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

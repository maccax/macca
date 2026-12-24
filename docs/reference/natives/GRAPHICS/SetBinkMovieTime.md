---
name: SetBinkMovieTime
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# SetBinkMovieTime

Moves a movie of the game to a place: 0.0 plays it again, or makes a loop.

```lua
SetBinkMovieTime(movie: integer, percentage: number): void
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.
- `percentage` (number): The place, from 0.0, its beginning, to 100.0, its end.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026. Back to 0.0 takes less than a second, during the movie or after its end. Further on, it takes two to four seconds, and GetBinkMovieTime gives the old place until then.

## Example

```lua
-- client: a movie that starts again when it ends
CreateThread(function()
    local movie = SetBinkMovie('TV/INFO_SWMP')
    if movie == -1 then return end
    local start = GetGameTimer()
    while GetGameTimer() - start < 60000 do
        PlayBinkMovie(movie)
        if GetBinkMovieTime(movie) >= 99.0 then SetBinkMovieTime(movie, 0.0) end
        if GetBinkMovieState(movie) == 2 then DrawRectRt(movie, 0.5, 0.42, 0.62, 0.62, 0.0, 255, 255, 255, 255) end
        Wait(0)
    end
    StopBinkMovie(movie)
    ReleaseBinkMovie(movie)
end)
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

---
name: SetBinkMovie
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# SetBinkMovie

Opens a movie of the game: an advert, a TV programme, the news, an arcade game, a video of the phone. It is ready half a second to a second later, when GetBinkMovieState gives 2.

```lua
SetBinkMovie(movie: Hash, ownCopy: boolean = false, option: boolean = false, variant: integer = 0, secondOption: boolean = false, startSeconds: number = 0.0): integer
```

## Parameters

- `movie` (Hash): The movie, by its name or its hash: [movies.md](../../movies.md) has the 796 of them, for example "TV/INFO_SWMP".
- `ownCopy` (boolean): True opens it once more when it is open already; false gives the number of the one that is open.
- `option` (boolean): Role unknown: the game leaves it false.
- `variant` (integer): Role unknown: leave 0, Macca refuses the rest.
- `secondOption` (boolean): Role unknown: the game leaves it false.
- `startSeconds` (number): Where to start, in seconds; past the end, it starts over from the beginning.

## Returns

The number of the movie, 0 to 7, or -1 when the game does not open it: no movie of that name, or eight are open already.

## Notes

Client only. Tried in the game on 24/12/2026; ownCopy was read in the game, not tried yet. The game has room for eight movies, all resources together: give yours back with StopBinkMovie, then ReleaseBinkMovie. Macca gives back those of a resource that stops. The 796 names of the list were all accepted by the game; test the number all the same, eight movies may be open already. Asked for twice, a movie keeps the same number. Given back, then asked for again, it starts at startSeconds.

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

See also: PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie

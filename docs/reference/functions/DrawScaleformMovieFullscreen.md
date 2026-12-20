---
name: DrawScaleformMovieFullscreen
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawScaleformMovieFullscreen

Draws a movie, for this frame.

```lua
DrawScaleformMovieFullscreen(movie: integer, r: integer, g: integer, b: integer, a: integer, p5?: integer): void
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.
- `p5` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. To call at every frame. Only the opacity changes something: each movie keeps its own colours. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local movie = RequestScaleformMovie('instructional_buttons')
BeginScaleformMovieMethod(movie, 'CLEAR_ALL')
EndScaleformMovieMethod()
BeginScaleformMovieMethod(movie, 'SET_DATA_SLOT')
ScaleformMovieMethodAddParamInt(0)
ScaleformMovieMethodAddParamPlayerNameString(GetControlInstructionalButton(2, 191, true))
ScaleformMovieMethodAddParamTextureNameString('Open')
EndScaleformMovieMethod()
-- then, at every frame
DrawScaleformMovieFullscreen(movie, 255, 255, 255, 255, 0)
```

See also: RequestScaleformMovie

---
name: EndScaleformMovieMethod
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# EndScaleformMovieMethod

Sends the call to the movie.

```lua
EndScaleformMovieMethod(): void
```

## Returns

No return value.

## Notes

Client only. PopScaleformMovieFunctionVoid is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

See also: BeginScaleformMovieMethod

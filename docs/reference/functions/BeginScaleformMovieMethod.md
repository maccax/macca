---
name: BeginScaleformMovieMethod
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# BeginScaleformMovieMethod

Starts a call to a movie. Add its parameters, then call EndScaleformMovieMethod.

```lua
BeginScaleformMovieMethod(movie: integer, method: string): boolean
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.
- `method` (string): The method: SET_DATA_SLOT, SHOW_SHARD_WASTED_MP_MESSAGE...

## Returns

false when the movie is not loaded.

## Notes

Client only. PushScaleformMovieFunction is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

See also: EndScaleformMovieMethod, ScaleformMovieMethodAddParamInt

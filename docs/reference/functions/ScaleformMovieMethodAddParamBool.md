---
name: ScaleformMovieMethodAddParamBool
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# ScaleformMovieMethodAddParamBool

Adds a boolean to the call started by BeginScaleformMovieMethod.

```lua
ScaleformMovieMethodAddParamBool(value: boolean): void
```

## Parameters

- `value` (boolean): The parameter.

## Returns

No return value.

## Notes

Client only. PushScaleformMovieFunctionParameterBool is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

---
name: GetControlInstructionalButtonsString
kind: function
category: PAD
status: stable
confidence: verified
---

# GetControlInstructionalButtonsString

Gives the key of a control, or its button when the player holds a controller.

```lua
GetControlInstructionalButtonsString(group: integer, control: integer, p2?: boolean): string
```

## Parameters

- `group` (integer): Read and ignored.
- `control` (integer): A control number of the previous game.
- `p2` (boolean): Read and ignored.

## Returns

A code for ScaleformMovieMethodAddParamPlayerNameString, like t_E.

## Notes

Client only. GetControlInstructionalButton is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

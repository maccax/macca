---
name: RequestScaleformMovie
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# RequestScaleformMovie

Asks for a Scaleform movie.

```lua
RequestScaleformMovie(name: string): integer
```

## Parameters

- `name` (string): The name of the movie.

## Returns

Its number; the same one when this resource asks again.

## Notes

Client only. The game has none of the movies of the previous game. Macca redraws instructional_buttons, mp_big_message_freemode, midsized_message, mp_mission_name_freemode, breaking_news and countdown; mp_menu_glare loads and shows nothing. Any other name loads, draws nothing, and says so once in the console. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

See also: HasScaleformMovieLoaded, BeginScaleformMovieMethod, DrawScaleformMovieFullscreen

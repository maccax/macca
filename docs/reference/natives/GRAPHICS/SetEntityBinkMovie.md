---
name: SetEntityBinkMovie
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# SetEntityBinkMovie

Shows a movie of the game on the screen of an object: a television that works in a bar, an advert in a shop window.

```lua
SetEntityBinkMovie(entity: Entity, screen: integer, movie: integer): boolean
```

## Parameters

- `entity` (Entity): A television, a computer screen: an object with a screen.
- `screen` (integer): 0, its only screen.
- `movie` (integer): The number SetBinkMovie gave, or -1 to take the movie off.

## Returns

true when the object takes the movie. Some take it and stay black: see the notes.

## Notes

Client only. Tried in the game on 24/12/2026. Of the 90 screens of the game tried, these twelve show a movie: prop_am_tv_01a, 01b, 02a, 02b, 02c, 03a, 03b, 04b, 06a, 06b, 08b, prop_am_monitor_lcd_01g. A television of the map works too: find it with GetClosestObjectOfType. Several screens can share one movie. When the resource stops, Macca takes the movie off its screens, then gives it back.

## Example

```lua
-- client: a television in front of me shows the swamp
CreateThread(function()
    local movie = SetBinkMovie('TV/INFO_SWMP')
    if movie == -1 then return end
    local tv = CreateObject('prop_am_tv_01a', GetOffsetFromEntityInWorldCoords(PlayerPedId(), 0.0, 2.0, 0.0))
    FreezeEntityPosition(tv, true)
    SetEntityScreenOn(tv, true)
    SetEntityBinkMovie(tv, 0, movie)
    while DoesEntityExist(tv) do
        PlayBinkMovie(movie)
        Wait(0)
    end
end)
```

See also: SetBinkMovie, SetEntityScreenOn

---
name: GetForcedWeather
kind: native
category: MISC
status: stable
confidence: verified
---

# GetForcedWeather

Writes the two forced-weather keys. An unset entry gives zero.

```lua
GetForcedWeather(): (Hash, Hash)
```

## Returns

- `forcedWeather` (Hash): Forced weather, zero if unset.
- `secondaryWeather` (Hash): Secondary forced weather or zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local forcedWeather, secondaryWeather = GetForcedWeather()
print(forcedWeather, secondaryWeather)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

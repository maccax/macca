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

Client only. While the sky moves to another weather, the second one says which. The same name twice: the game has let go of it, and is about to go back to its own.

## Example

```lua
local forcedWeather, secondaryWeather = GetForcedWeather()
print(forcedWeather, secondaryWeather)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

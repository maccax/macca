---
name: GetCurrWeatherState
kind: native
category: MISC
status: stable
confidence: verified
---

# GetCurrWeatherState

Writes the source weather, destination weather and current transition weight.

```lua
GetCurrWeatherState(): (Hash, Hash, number)
```

## Returns

- `fromWeather` (Hash): Starting weather hash.
- `toWeather` (Hash): Target weather hash.
- `blend` (number): Transition progress.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local fromWeather, toWeather, blend = GetCurrWeatherState()
print(fromWeather, toWeather, blend)
```

See also: GetRainLevel, ClearWeatherTypePersist, SetCurrWeatherState, SetRain

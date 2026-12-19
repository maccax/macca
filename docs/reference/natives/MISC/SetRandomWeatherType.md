---
name: SetRandomWeatherType
kind: native
category: MISC
status: stable
confidence: strong
---

# SetRandomWeatherType

Selects a random weather type and optionally applies the weather eligibility filter.

```lua
SetRandomWeatherType(filterWeather: boolean): void
```

## Parameters

- `filterWeather` (boolean): True scans for an eligible weather entry. False accepts the initial random selection.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetRandomWeatherType(true)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

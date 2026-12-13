---
name: SetRandomWeatherType
kind: native
category: MISC
status: experimental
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

Client only.

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

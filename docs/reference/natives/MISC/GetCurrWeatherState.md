---
name: GetCurrWeatherState
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetCurrWeatherState

Writes the source weather, destination weather and current transition weight.

```lua
GetCurrWeatherState(fromWeather: out Hash, toWeather: out Hash, blend: out number): void
```

## Parameters

- `fromWeather` (out Hash): Source or destination weather name key as indicated, in transition order.
- `toWeather` (out Hash): Source or destination weather name key as indicated, in transition order.
- `blend` (out number): Weather transition weight, expressed as a floating-point fraction.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetRainLevel, ClearWeatherTypePersist, SetCurrWeatherState, SetRain

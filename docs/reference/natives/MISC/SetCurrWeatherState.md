---
name: SetCurrWeatherState
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetCurrWeatherState

Sets two weather types and their transition weight.

```lua
SetCurrWeatherState(fromWeather: Hash, toWeather: Hash, blend: number, frozen: boolean): void
```

## Parameters

- `fromWeather` (Hash): Source or destination weather name key as indicated, in transition order.
- `toWeather` (Hash): Source or destination weather name key as indicated, in transition order.
- `blend` (number): Weather transition weight, expressed as a floating-point fraction.
- `frozen` (boolean): True holds the weather progression. False releases it.

## Returns

No direct return value.

## Notes

Client only.

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetRain

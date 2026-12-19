---
name: SetCurrWeatherState
kind: native
category: MISC
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCurrWeatherState(fromWeather, toWeather, 1.0, true)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetRain

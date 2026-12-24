---
name: GetWeatherBlendAndTemperaturesAtTime
kind: native
category: WEATHER
status: stable
confidence: verified
---

# GetWeatherBlendAndTemperaturesAtTime

Reads the two weathers of a moment, how they blend, and their temperatures: in Celsius, or in the unit the player chose.

```lua
GetWeatherBlendAndTemperaturesAtTime(sampleTime: number, useDisplayUnits: boolean): (Hash, Hash, number, number, number)
```

## Parameters

- `sampleTime` (number): Time passed to the weather sampler. Samples include 0 and 24.
- `useDisplayUnits` (boolean): False leaves Celsius values in place. True allows the unit setting to select Fahrenheit.

## Returns

- `firstWeatherKey` (Hash): The first weather.
- `secondWeatherKey` (Hash): The second one.
- `blend` (number): How far it has gone from the first to the second.
- `firstTemperature` (number): The temperature of the first.
- `secondTemperature` (number): The temperature of the second.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local firstWeatherKey, secondWeatherKey, blend, firstTemperature, secondTemperature = GetWeatherBlendAndTemperaturesAtTime(1.0, true)
print(firstWeatherKey, secondWeatherKey, blend, firstTemperature, secondTemperature)
```

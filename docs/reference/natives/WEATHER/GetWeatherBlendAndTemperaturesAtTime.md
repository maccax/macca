---
name: GetWeatherBlendAndTemperaturesAtTime
kind: native
category: WEATHER
status: stable
confidence: verified
---

# GetWeatherBlendAndTemperaturesAtTime

Samples two weather records and their blend. It writes two temperatures and can convert Celsius to Fahrenheit when the display setting calls for it.

```lua
GetWeatherBlendAndTemperaturesAtTime(sampleTime: number, useDisplayUnits: boolean): (Hash, Hash, number, number, number)
```

## Parameters

- `sampleTime` (number): Time passed to the weather sampler. Samples include 0 and 24.
- `useDisplayUnits` (boolean): False leaves Celsius values in place. True allows the unit setting to select Fahrenheit.

## Returns

- `firstWeatherKey` (Hash): firstWeatherKey
- `secondWeatherKey` (Hash): secondWeatherKey
- `blend` (number): blend
- `firstTemperature` (number): firstTemperature
- `secondTemperature` (number): secondTemperature

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local firstWeatherKey, secondWeatherKey, blend, firstTemperature, secondTemperature = GetWeatherBlendAndTemperaturesAtTime(1.0, true)
print(firstWeatherKey, secondWeatherKey, blend, firstTemperature, secondTemperature)
```

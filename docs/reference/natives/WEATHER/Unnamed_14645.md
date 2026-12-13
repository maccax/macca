---
name: Unnamed_14645
kind: native
category: WEATHER
status: experimental
confidence: guess
---

# Unnamed_14645

Samples two weather records and their blend. It writes two temperatures and can convert Celsius to Fahrenheit when the display setting calls for it.

```lua
Unnamed_14645(sampleTime: number, firstWeatherKey: script reference, secondWeatherKey: script reference, blend: script reference, firstTemperature: script reference, secondTemperature: script reference, useDisplayUnits: boolean): void
```

## Parameters

- `sampleTime` (number): Time passed to the weather sampler. Samples include 0 and 24. Observed values: 24, 0.
- `firstWeatherKey` (script reference): Writable first weather key, 32 bits.
- `secondWeatherKey` (script reference): Writable second weather key, 32 bits.
- `blend` (script reference): Writable floating-point blend of the two records.
- `firstTemperature` (script reference): First floating-point temperature output.
- `secondTemperature` (script reference): Second floating-point temperature output.
- `useDisplayUnits` (boolean): False leaves Celsius values in place. True allows the unit setting to select Fahrenheit. Observed values: 1, 0.

## Returns

No return value.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_14645` is a placeholder. An idea? Open an issue.

---
name: GetRainLevel
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetRainLevel

Reads the current rain level as a floating-point intensity.

```lua
GetRainLevel(): number
```

## Returns

Current precipitation level as a real number. Absolute calibration is unconfirmed.

## Notes

Client only.

See also: GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState, SetRain

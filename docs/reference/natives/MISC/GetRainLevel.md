---
name: GetRainLevel
kind: native
category: MISC
status: stable
confidence: strong
---

# GetRainLevel

Reads the current rain level as a floating-point intensity.

```lua
GetRainLevel(): number
```

## Returns

Current precipitation level as a real number. Absolute calibration is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRainLevel())
```

See also: GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState, SetRain

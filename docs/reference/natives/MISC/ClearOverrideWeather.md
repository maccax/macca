---
name: ClearOverrideWeather
kind: native
category: MISC
status: stable
confidence: strong
---

# ClearOverrideWeather

Removes the weather override and restores the controller's selected weather.

```lua
ClearOverrideWeather(): void
```

## Returns

No return value.

## Notes

Client only. It does not release a weather set by SetWeatherType: ClearWeatherTypePersist does.

## Example

```lua
ClearOverrideWeather()
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

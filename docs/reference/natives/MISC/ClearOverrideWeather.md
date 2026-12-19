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

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearOverrideWeather()
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

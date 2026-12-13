---
name: GetForcedWeather
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetForcedWeather

Writes the two forced-weather keys. An unset entry gives zero.

```lua
GetForcedWeather(forcedWeather: out Hash, secondaryWeather: out Hash): void
```

## Parameters

- `forcedWeather` (out Hash): Writable name key for this forced-weather slot, or zero if unset.
- `secondaryWeather` (out Hash): Writable name key for this forced-weather slot, or zero if unset.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

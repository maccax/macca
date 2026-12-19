---
name: GetNextWeatherTypeHashName
kind: native
category: MISC
status: stable
confidence: strong
---

# GetNextWeatherTypeHashName

Returns the name key of the next weather type.

```lua
GetNextWeatherTypeHashName(): Hash
```

## Returns

The 32-bit key naming the next weather type.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNextWeatherTypeHashName())
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

---
name: SetWeatherTypeNowPersist
kind: function
category: WEATHER
status: stable
confidence: strong
---

# SetWeatherTypeNowPersist

Changes the weather at once and keeps it.

```lua
SetWeatherTypeNowPersist(weather: string): void
```

## Parameters

- `weather` (string): A weather of the game (AM_Sunny, AM_Rain, AM_Thunder_Storm, AM_Fog, AM_Shower, AM_OVERCAST_LIGHT) or a common name of the previous game (EXTRASUNNY, CLOUDS, RAIN, THUNDER, FOGGY).

## Returns

No return value.

## Notes

Client only. For this player only. Let it go with SetWeatherTypeFrozen(false). The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetWeatherTypeNowPersist('RAIN')
```

See also: SetWeatherType, SetWeatherTypeFrozen

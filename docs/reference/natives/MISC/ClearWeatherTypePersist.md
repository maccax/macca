---
name: ClearWeatherTypePersist
kind: native
category: MISC
status: stable
confidence: strong
---

# ClearWeatherTypePersist

Releases persistent weather selection so the weather controller can advance.

```lua
ClearWeatherTypePersist(): void
```

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearWeatherTypePersist()
```

See also: GetRainLevel, GetCurrWeatherState, SetCurrWeatherState, SetRain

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

No return value.

## Notes

Client only. It releases a weather set by SetWeatherType. With macca-world, the weather of the server comes back, most often within a second; without it, the sky goes back to the game's own.

## Example

```lua
ClearWeatherTypePersist()
```

See also: GetRainLevel, GetCurrWeatherState, SetCurrWeatherState, SetRain

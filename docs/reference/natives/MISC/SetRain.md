---
name: SetRain
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetRain

Sets the rain intensity override.

```lua
SetRain(intensity: number): void
```

## Parameters

- `intensity` (number): Floating-point strength of the specified effect. Clamping and absolute units are unconfirmed. Observed examples include 0.

## Returns

No direct return value.

## Notes

Client only.

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

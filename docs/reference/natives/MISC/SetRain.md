---
name: SetRain
kind: native
category: MISC
status: stable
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

Client only. Seen in game on 23/12/2026: it changes nothing under am_heavyrain, where GetRainLevel already gives 1.0.

## Example

```lua
SetRain(1.0)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

---
name: SetWeatherTypeFrozen
kind: native
category: MISC
status: stable
confidence: strong
---

# SetWeatherTypeFrozen

Freezes or resumes weather progression.

```lua
SetWeatherTypeFrozen(frozen: boolean): void
```

## Parameters

- `frozen` (boolean): True holds the weather progression. False releases it.

## Returns

No direct return value.

## Notes

Client only. Used by macca-world so the server's weather replaces the game's cycle.

## Example

```lua
SetWeatherTypeNow(GetHashKey('AM_Rain'), true, true, false, 0.0, false, false)
SetWeatherTypeFrozen(true)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetCurrWeatherState

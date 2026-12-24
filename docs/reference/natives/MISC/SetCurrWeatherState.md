---
name: SetCurrWeatherState
kind: native
category: MISC
status: stable
confidence: strong
---

# SetCurrWeatherState

Sets two weather types and their transition weight.

```lua
SetCurrWeatherState(fromWeather: Hash, toWeather: Hash, blend: number, frozen: boolean): void
```

## Parameters

- `fromWeather` (Hash): The weather it starts from.
- `toWeather` (Hash): The weather it goes to.
- `blend` (number): How far the change is, from 0.0 (the first) to 1.0 (the second).
- `frozen` (boolean): True holds the weather progression. False releases it.

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026: called again at each frame with a blend that goes from 0.0 to 1.0, it turns one sky into the other little by little. SetWeatherType then SetWeatherTypeFrozen keep the last one.

## Example

```lua
-- the sky goes from clear to stormy in twenty seconds, and stays so
CreateThread(function()
    local start, blend = GetGameTimer(), 0.0
    while blend < 1.0 do
        blend = math.min((GetGameTimer() - start) / 20000, 1.0)
        SetCurrWeatherState('AM_Clear', 'AM_Thunder_Storm', blend, true)
        Wait(0)
    end
    SetWeatherType('AM_Thunder_Storm', true, true, false, 0.0, false, true)
    SetWeatherTypeFrozen(true)
end)
```

See also: GetRainLevel, GetCurrWeatherState, ClearWeatherTypePersist, SetRain

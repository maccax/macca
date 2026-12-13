---
name: SetWeatherTypeNow
kind: native
category: MISC
status: stable
confidence: verified
---

# SetWeatherTypeNow

Changes the weather to the selected weather type.

```lua
SetWeatherTypeNow(weatherType: Hash, optionA: boolean = true, optionB: boolean = true, transition: boolean, duration: number, optionE: boolean, optionF: boolean): void
```

## Parameters

- `weatherType` (Hash): Weather name or hash, e.g. "am_clear" or "thunderstorm".
- `optionA` (boolean): Additional option. Its gameplay effect remains unknown. Default is true.
- `optionB` (boolean): Additional option. Its gameplay effect remains unknown. Default is true.
- `transition` (boolean): Selects the weather transition path. false is used for immediate changes.
- `duration` (number): Weather transition duration. Use 0.0 for an immediate change. Its unit is unconfirmed.
- `optionE` (boolean): Additional option. Its gameplay effect remains unknown.
- `optionF` (boolean): Additional option. Its gameplay effect remains unknown.

## Returns

No return value.

## Notes

Client only. An immediate change uses true, true, false, 0.0, false, true after the weather name. The individual flag effects and transition time unit remain unconfirmed.

## Example

```lua
SetWeatherTypeNow("am_clear", true, true, false, 0.0, false, true)
```

See also: GetPrevWeatherTypeHashName

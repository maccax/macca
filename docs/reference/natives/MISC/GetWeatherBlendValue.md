---
name: GetWeatherBlendValue
kind: native
category: MISC
status: stable
confidence: strong
---

# GetWeatherBlendValue

Returns a value associated with a weather type for use during transitions. Its unit is unknown.

```lua
GetWeatherBlendValue(weatherType: Hash, alternate: boolean): number
```

## Parameters

- `weatherType` (Hash): Key of the current or next weather type.
- `alternate` (boolean): Enables an extra check when selecting the weather value.

## Returns

Single-precision number. Reads a weather-related floating-point value for a selector and can apply an additional condition.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeatherBlendValue(weatherType, true))
```

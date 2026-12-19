---
name: GetWeatherBlendValue
kind: native
category: MISC
status: experimental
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

Experimental client call.

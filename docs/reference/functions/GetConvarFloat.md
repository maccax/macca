---
name: GetConvarFloat
kind: function
category: CONVAR
status: stable
confidence: verified
---

# GetConvarFloat

Reads a configuration variable as a floating-point number.

```lua
GetConvarFloat(convarName: string, defaultValue: number = 0): number
```

## Parameters

- `convarName` (string): Configuration variable name.
- `defaultValue` (number): Value returned when the setting is missing or cannot be converted. Default is 0.

## Returns

Converted number or the fallback.

## Notes

Client and server.

## Example

```lua
print(GetConvarFloat("example_scale", 1.0))
```

See also: GetConvar

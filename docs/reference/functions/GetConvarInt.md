---
name: GetConvarInt
kind: function
category: CONVAR
status: stable
confidence: verified
---

# GetConvarInt

Reads a configuration variable as an integer. Decimal values are truncated and true or false become 1 or 0.

```lua
GetConvarInt(convarName: string, defaultValue: integer = 0): integer
```

## Parameters

- `convarName` (string): Configuration variable name.
- `defaultValue` (integer): Value returned when the setting is missing or cannot be converted. Default is 0.

## Returns

Converted integer or the fallback.

## Notes

Client and server.

## Example

```lua
print(GetConvarInt("example_count", 1))
```

See also: GetConvar

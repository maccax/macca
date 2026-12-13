---
name: GetConvar
kind: function
category: CONVAR
status: stable
confidence: verified
---

# GetConvar

Reads a configuration variable as text.

```lua
GetConvar(convarName: string, defaultValue: string?): string?
```

## Parameters

- `convarName` (string): Configuration variable name.
- `defaultValue` (string?): Value returned when the setting is missing or cannot be converted.

## Returns

Stored text, or the supplied fallback (nil if omitted).

## Notes

Client and server.

## Example

```lua
print(GetConvar("example_mode", "normal"))
```

See also: SetConvar, SetConvarReplicated

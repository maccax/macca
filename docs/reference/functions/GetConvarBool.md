---
name: GetConvarBool
kind: function
category: CONVAR
status: stable
confidence: verified
---

# GetConvarBool

Reads a Boolean configuration value. It recognizes true/false, 1/0, yes/no and on/off without regard to case.

```lua
GetConvarBool(convarName: string, defaultValue: boolean = false): boolean
```

## Parameters

- `convarName` (string): Configuration variable name.
- `defaultValue` (boolean): Value returned when the setting is missing or cannot be converted. Default is false.

## Returns

Converted boolean or the fallback.

## Notes

Client and server.

## Example

```lua
print(GetConvarBool("example_visible", true))
```

See also: GetConvar

---
name: SetConvar
kind: function
category: CONVAR
status: stable
confidence: verified
---

# SetConvar

Sets a configuration variable on the server.

```lua
SetConvar(convarName: string, value: string): void
```

## Parameters

- `convarName` (string): Configuration variable name.
- `value` (string): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Server only.

## Example

```lua
SetConvar("example_mode", "normal")
```

See also: GetConvar, SetConvarReplicated

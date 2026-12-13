---
name: SetConvarReplicated
kind: function
category: CONVAR
status: stable
confidence: verified
---

# SetConvarReplicated

Sets a server configuration variable and requests replication to clients.

```lua
SetConvarReplicated(convarName: string, value: string): void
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
SetConvarReplicated("example_visible", "true")
```

See also: GetConvar, SetConvar

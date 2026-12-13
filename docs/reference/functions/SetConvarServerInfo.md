---
name: SetConvarServerInfo
kind: function
category: CONVAR
status: stable
confidence: verified
---

# SetConvarServerInfo

Sets a server variable using the local server-setting path.

```lua
SetConvarServerInfo(convarName: string, value: string): void
```

## Parameters

- `convarName` (string): Configuration variable name.
- `value` (string): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Server only. This version does not publish a separate server-info record.

## Example

```lua
SetConvarServerInfo("example_title", "Session")
```

See also: GetConvar

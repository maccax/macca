---
name: json.decode
kind: function
category: DATA
status: stable
confidence: verified
---

# json.decode

Decodes JSON text to a Lua value.

```lua
json.decode(jsonText: string): (any, string?)
```

## Parameters

- `jsonText` (string): JSON text to parse.

## Returns

Decoded value and nil on success, or nil and an error message on failure.

## Notes

Client and server.

## Example

```lua
local value, err = json.decode('{"enabled":true}')
if err then print(err) else print(value.enabled) end
```

See also: json.encode

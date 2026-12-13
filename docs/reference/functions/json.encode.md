---
name: json.encode
kind: function
category: DATA
status: stable
confidence: verified
---

# json.encode

Serializes a supported Lua value as JSON.

```lua
json.encode(value: any, options: table?): string
```

## Parameters

- `value` (any): Value in the type indicated by the signature.
- `options` (table?): Optional table with boolean indent and sort_keys fields.

## Returns

JSON text. An unsupported value raises a Lua error.

## Notes

Client and server.

## Example

```lua
print(json.encode({ visible = true }, { indent = true }))
```

See also: json.decode, SendNUIMessage

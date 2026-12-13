---
name: msgpack.unpack
kind: function
category: DATA
status: stable
confidence: verified
---

# msgpack.unpack

Decodes successive MessagePack values from a binary string.

```lua
msgpack.unpack(data: string): ...
```

## Parameters

- `data` (string): Binary MessagePack sequence to decode.

## Returns

One Lua return value per encoded value. Malformed data raises an error.

## Notes

Client and server.

## Example

```lua
local label, n = msgpack.unpack(msgpack.pack("points", 12))
print(label, n)
```

See also: msgpack.pack

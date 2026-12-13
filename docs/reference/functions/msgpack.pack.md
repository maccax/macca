---
name: msgpack.pack
kind: function
category: DATA
status: stable
confidence: verified
---

# msgpack.pack

Encodes successive Lua values into one MessagePack byte string.

```lua
msgpack.pack(...: any): string
```

## Parameters

- `...` (any): Additional arguments in call order.

## Returns

Binary string containing each value in order.

## Notes

Client and server.

## Example

```lua
local bytes = msgpack.pack("points", 12)
print(#bytes)
```

See also: msgpack.unpack

---
name: network_datagramBufferBytes
kind: convar
set_with: set (server only)
default: 8192
read_by: server
---

# network_datagramBufferBytes

Outgoing datagram queue per player. A short queue drops more old poses.

## Values

1280 to 8192 (bytes)

## Example

```cfg
set network_datagramBufferBytes 8192
```

---
name: network_port
kind: convar
set_with: set (server only)
default: 30121
read_by: server
---

# network_port

The UDP port (QUIC). Players do not have to type 30121; any other port goes after the address (`example.com:31143`). The public endpoints share it over TCP.

## Values

1 to 65535

## Example

```cfg
set network_port 30121
```

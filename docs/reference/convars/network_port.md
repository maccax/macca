---
name: network_port
kind: convar
set_with: set (server only)
default: 30130
read_by: server
---

# network_port

The UDP port (QUIC). Players only join servers in this range. The public endpoints share it over TCP.

## Values

30120 to 30139

## Example

```cfg
set network_port 30130
```

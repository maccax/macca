---
name: network_congestionControl
kind: convar
set_with: set (server only)
default: cubic
read_by: server
---

# network_congestionControl

Congestion control: cubic (proven) or bbr (holds a lossy network better; experimental).

## Values

cubic or bbr

## Example

```cfg
set network_congestionControl cubic
```

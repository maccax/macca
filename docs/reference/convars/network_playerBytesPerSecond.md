---
name: network_playerBytesPerSecond
kind: convar
set_with: set (server only)
default: 64000
read_by: server
---

# network_playerBytesPerSecond

Each player's budget, in each direction.

## Values

bytes per second, 0 for no limit

## Example

```cfg
set network_playerBytesPerSecond 64000
```

---
name: network_congestionControl
kind: convar
set_with: set (server only)
default: cubic
read_by: server
---

# network_congestionControl

Congestion control. cubic: a few lost packets never slow the game below 64 KB per second for each player; a line that overflows does. bbr: measures the line instead of the losses; experimental.

## Values

cubic or bbr

## Example

```cfg
set network_congestionControl cubic
```

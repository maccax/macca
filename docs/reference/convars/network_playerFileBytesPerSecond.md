---
name: network_playerFileBytesPerSecond
kind: convar
set_with: set (server only)
default: 8388608
read_by: server
---

# network_playerFileBytesPerSecond

Each player's budget for files (the resources they download) and for what the server tells them as they join (its settings, the global state, the state of each player there), apart from the scripts' budget. 8 MiB/s by default.

## Values

bytes per second, 0 for no limit

## Example

```cfg
set network_playerFileBytesPerSecond 8388608
```

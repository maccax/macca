---
name: network_playerFileBytesPerSecond
kind: convar
set_with: set (server only)
default: 8388608
read_by: server
---

# network_playerFileBytesPerSecond

Each player's budget for files (the code of the resources they download), apart from the scripts' budget. 8 MiB/s by default.

## Values

bytes per second, 0 for no limit

## Example

```cfg
set network_playerFileBytesPerSecond 8388608
```

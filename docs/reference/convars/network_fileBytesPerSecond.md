---
name: network_fileBytesPerSecond
kind: convar
set_with: set (server only)
default: 16777216
read_by: server
---

# network_fileBytesPerSecond

The files budget of all players together. On a small upload link, set it below its speed so downloads never crowd out the scripts. Downloads before entering take three quarters of it at most: those who play keep a share. 16 MiB/s by default.

## Values

bytes per second, 0 for no limit

## Example

```cfg
set network_fileBytesPerSecond 16777216
```

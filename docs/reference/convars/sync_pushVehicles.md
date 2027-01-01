---
name: sync_pushVehicles
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_pushVehicles

A parked vehicle that a player bumps into moves for everyone, and stays where it ends up. 0: it always goes back to its place.

## Values

0 or 1

## Example

```cfg
set sync_pushVehicles 1
```

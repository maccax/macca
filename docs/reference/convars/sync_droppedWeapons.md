---
name: sync_droppedWeapons
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_droppedWeapons

A weapon on the ground is the same for everyone and only one player picks it up; it disappears after three minutes. 0: each player their own.

## Values

0 or 1

## Example

```cfg
set sync_droppedWeapons 1
```

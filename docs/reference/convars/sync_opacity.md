---
name: sync_opacity
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_opacity

A player, or the vehicle they drive, that a script makes invisible or see-through (SetEntityVisible, SetEntityAlpha) is so for the others too. 0: the others always see every player. A cheater can hide the same way: set 0 if none of your scripts hides players.

## Values

0 or 1

## Example

```cfg
set sync_opacity 1
```

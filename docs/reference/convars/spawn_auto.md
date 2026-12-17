---
name: spawn_auto
kind: convar
set_with: setr (also sent to every player)
default: 1
read_by: macca-spawn
---

# spawn_auto

The player appears automatically on arrival, at a point of the macca-spawn resource, with the ground loaded under it, while the loading screen is still shown. 0: another resource spawns the player (exports['macca-spawn']:spawnPlayer).

## Values

0 or 1

## Example

```cfg
setr spawn_auto 1
```

---
name: spawn_auto
kind: convar
set_with: setr (also sent to every player)
default: 0
read_by: macca-spawn
---

# spawn_auto

With the optional macca-spawn resource (`ensure macca-spawn`), 1: the player appears automatically on arrival, at a point of the resource, with the ground loaded under it, while the loading screen is still shown. 0 (default): another resource spawns the player (exports['macca-spawn']:spawnPlayer).

## Values

0 or 1

## Example

```cfg
setr spawn_auto 0
```

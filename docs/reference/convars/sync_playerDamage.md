---
name: sync_playerDamage
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_playerDamage

Hits between players: the shooter reports the hit, the server passes it to the player hit (same instance, 500 m and 30 hits per second at most). 0: no damage from one player to another.

## Values

0 or 1

## Example

```cfg
set sync_playerDamage 1
```

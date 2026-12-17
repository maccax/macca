---
name: sync_explosions
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_explosions

A player's grenades, rockets and other explosions are seen by the others, with their damage. 0: never. With sync_playerDamage 0 they are not seen either.

## Values

0 or 1

## Example

```cfg
set sync_explosions 1
```

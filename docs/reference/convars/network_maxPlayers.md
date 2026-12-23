---
name: network_maxPlayers
kind: convar
set_with: set (server only)
default: 64
read_by: server
---

# network_maxPlayers

The most players in the game at once. Those who wait at the door do not count: see network_maxWaiting.

## Values

a number

## Example

```cfg
set network_maxPlayers 64
```

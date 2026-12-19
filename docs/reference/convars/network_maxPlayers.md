---
name: network_maxPlayers
kind: convar
set_with: set (server only)
default: 64
read_by: server
---

# network_maxPlayers

The most players at once, including those a resource makes wait at the door (playerConnecting).

## Values

a number

## Example

```cfg
set network_maxPlayers 64
```

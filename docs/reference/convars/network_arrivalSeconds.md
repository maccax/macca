---
name: network_arrivalSeconds
kind: convar
set_with: set (server only)
default: 180
read_by: server
---

# network_arrivalSeconds

How long a slot is kept for a player who was waiting in the launcher, once their turn has come: the time for their game to start and connect. Past it, the slot goes to the next one, and playerDropped is not triggered, since they were never a player.

## Values

seconds, from 5 to 3600

## Example

```cfg
set network_arrivalSeconds 180
```

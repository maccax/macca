---
name: network_resumeSeconds
kind: convar
set_with: set (server only)
default: 30
read_by: server
---

# network_resumeSeconds

How long a player's session waits for their connection to come back (place, state, resources); playerDropped only at the end. If the player comes back with a new game before that, their former session ends at once: playerDropped always comes before playerConnecting. 0: a lost connection is a departure.

## Values

seconds, 3600 at most; 0 to never wait

## Example

```cfg
set network_resumeSeconds 30
```

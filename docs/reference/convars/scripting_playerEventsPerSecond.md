---
name: scripting_playerEventsPerSecond
kind: convar
set_with: set (server only)
default: 50
read_by: server
---

# scripting_playerEventsPerSecond

The events (TriggerServerEvent, state bags, commands of the server) a player can send each second, on average. Beyond what is left of the burst, an event is refused and the log says so.

## Values

a number, 0 for no limit

## Example

```cfg
set scripting_playerEventsPerSecond 50
```

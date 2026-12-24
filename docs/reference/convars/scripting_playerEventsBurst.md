---
name: scripting_playerEventsBurst
kind: convar
set_with: set (server only)
default: 200
read_by: server
---

# scripting_playerEventsBurst

The events a player can send at once, for example when they open a menu that asks for a lot. The reserve fills up again at scripting_playerEventsPerSecond.

## Values

a number, 0 for no limit

## Example

```cfg
set scripting_playerEventsBurst 200
```

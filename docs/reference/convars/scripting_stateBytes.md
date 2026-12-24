---
name: scripting_stateBytes
kind: convar
set_with: set (server only)
default: 33554432
read_by: server
---

# scripting_stateBytes

What all the states of the server weigh together, in bytes: the global state, those of the players and those of the entities. Each player who joins receives them, so a large total makes everyone load longer. Beyond the limit, a script that writes gets an error.

## Values

bytes, 0 for no limit

## Example

```cfg
set scripting_stateBytes 33554432
```

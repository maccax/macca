---
name: scripting_playerStateBytes
kind: convar
set_with: set (server only)
default: 131072
read_by: server
---

# scripting_playerStateBytes

What the values players write themselves on one state (a player, an entity) weigh together, in bytes, keys included. A value that does not fit is not written, and the console names it once for each player; nothing else happens to them. What the scripts of the server write does not count.

## Values

bytes, 0 for no limit

## Example

```cfg
set scripting_playerStateBytes 131072
```

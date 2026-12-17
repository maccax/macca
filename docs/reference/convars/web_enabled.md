---
name: web_enabled
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# web_enabled

The public endpoints /info.json, /players.json and /dynamic.json, over TCP on the server's port, for server lists and bots. Nothing private by default: each player's name, ping and number.

## Values

0 or 1

## Example

```cfg
set web_enabled 1
```

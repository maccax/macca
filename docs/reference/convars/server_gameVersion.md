---
name: server_gameVersion
kind: convar
set_with: set (server only)
default: dev
read_by: server
---

# server_gameVersion

The game version this server plays on. Players' launcher starts that one, and a player on another version cannot enter. A game update changes nothing for the server until this setting changes. Shown in /info.json (gameVersion).

## Values

a game version

## Example

```cfg
set server_gameVersion dev
```

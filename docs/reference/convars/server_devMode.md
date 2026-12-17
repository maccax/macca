---
name: server_devMode
kind: convar
set_with: set (server only)
default: 0
read_by: server
---

# server_devMode

Development mode: a resource whose files change restarts by itself. Off in production.

## Values

0 or 1

## Example

```cfg
set server_devMode 0
```

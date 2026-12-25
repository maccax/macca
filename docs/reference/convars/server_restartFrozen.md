---
name: server_restartFrozen
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# server_restartFrozen

Whether a server that stopped answering is started again by itself. It counts as frozen when its scripts have done nothing for a minute, once it has finished starting; a computer that was asleep does not count. Its players come back on their own. More than five restarts in ten minutes, crashes included, and it stays stopped until somebody starts it. 0: it stays frozen, and the web console only says so. Needs the web console (`console_port`). Read when the program starts.

## Values

0 or 1

## Example

```cfg
set server_restartFrozen 1
```

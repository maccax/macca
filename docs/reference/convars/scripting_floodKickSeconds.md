---
name: scripting_floodKickSeconds
kind: convar
set_with: set (server only)
default: 0
read_by: server
---

# scripting_floodKickSeconds

Kicks a player whose events go over these limits for that many seconds without a break. 0: never, their events are only refused. Two seconds without a refusal, and the count starts again.

## Values

seconds, 0 for never

## Example

```cfg
set scripting_floodKickSeconds 0
```

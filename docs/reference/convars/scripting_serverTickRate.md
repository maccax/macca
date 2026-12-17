---
name: scripting_serverTickRate
kind: convar
set_with: set (server only)
default: 60
read_by: server
---

# scripting_serverTickRate

Server ticks per second. Scripts read it with GetServerTick(); the shared clock with GetNetworkTime().

## Values

30 to 120

## Example

```cfg
set scripting_serverTickRate 60
```

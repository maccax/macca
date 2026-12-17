---
name: network_attemptsPerMinute
kind: convar
set_with: set (server only)
default: 60
read_by: server
---

# network_attemptsPerMinute

Connection attempts allowed per minute from one IP address, after the burst.

## Values

a number, 0 for no limit

## Example

```cfg
set network_attemptsPerMinute 60
```

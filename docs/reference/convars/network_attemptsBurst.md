---
name: network_attemptsBurst
kind: convar
set_with: set (server only)
default: 30
read_by: server
---

# network_attemptsBurst

Connection attempts allowed at once from one IP address; beyond, they are ignored and logged. This PC is never limited.

## Values

a number, 0 for no limit

## Example

```cfg
set network_attemptsBurst 30
```

---
name: network_attemptsBurst
kind: convar
set_with: set (server only)
default: 30
read_by: server
---

# network_attemptsBurst

Connection attempts allowed at once from one IP address. Beyond, the address first proves that it receives, then it is ignored and logged: packets forged with someone else's address never close the door to them. An IPv6 address counts by its /64 block. This PC is never limited.

## Values

a number, 0 for no limit

## Example

```cfg
set network_attemptsBurst 30
```

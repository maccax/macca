---
name: network_maxWaiting
kind: convar
set_with: set (server only)
default: 64
read_by: server
---

# network_maxWaiting

How many more players may wait for a slot when the server is full, as long as a resource makes them wait (playerConnecting, deferrals): a queue needs no other setting. Without a queue, a full server refuses new players at once. If your resources let players through while the server is full, it takes it that you have no queue, and closes its door for five minutes, then ten, up to an hour.

## Values

a number, 0 for nobody

## Example

```cfg
set network_maxWaiting 64
```

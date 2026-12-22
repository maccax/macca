---
name: sync_moisture
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_moisture

A player that a script makes wet or sweaty (SetPedWetnessAmount, SetPedSweat) is so for the others too. Water and rain already wet the copy of a swimming player by themselves. 0: the others see the wetness and sweat of their own game only.

## Values

0 or 1

## Example

```cfg
set sync_moisture 1
```

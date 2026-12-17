---
name: sync_doors
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_doors

Doors a player pushes or breaks open also open for the others, at the same moment. 0: each player their own.

## Values

0 or 1

## Example

```cfg
set sync_doors 1
```

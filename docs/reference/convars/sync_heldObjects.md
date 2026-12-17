---
name: sync_heldObjects
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# sync_heldObjects

Objects a player holds or carries (a cup, a bag, their phone, a holstered gun) are seen by others, 4 per player at most. 0: never.

## Values

0 or 1

## Example

```cfg
set sync_heldObjects 1
```

---
name: sync_bodyMeters
kind: convar
set_with: set (server only)
default: 30
read_by: server
---

# sync_bodyMeters

Up to this distance, nearby players' gestures are copied in detail (28 main bones, 30 times a second); once copied, until 1.15 times this distance, so the edge does not switch them on and off at every step; beyond, the game animates them from their pace.

## Values

meters, 200 at most; 0 for never

## Example

```cfg
set sync_bodyMeters 30
```

---
name: sync_speedCheck
kind: convar
set_with: set (server only)
default: observe
read_by: server
---

# sync_speedCheck

Impossible poses (outside the world, over 300 m/s) are always dropped, without any sanction. Beyond the speed caps or after a jump: observe logs and accepts (script teleports pass); correct also drops them, including a script's teleport on the player's side.

## Values

observe or correct

## Example

```cfg
set sync_speedCheck observe
```

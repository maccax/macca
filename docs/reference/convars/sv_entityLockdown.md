---
name: sv_entityLockdown
kind: convar
set_with: set (server only)
default: inactive
read_by: server
---

# sv_entityLockdown

Whether the scripts of the players can create shared entities. inactive (the default): yes. relaxed or strict: no, only the resources of the server can; both do the same thing here. SetRoutingBucketEntityLockdownMode decides otherwise for one instance.

## Values

inactive, relaxed or strict

## Example

```cfg
set sv_entityLockdown inactive
```

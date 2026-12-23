---
name: sync_zoneExitMeters
kind: convar
set_with: set (server only)
default: 180
read_by: server
---

# sync_zoneExitMeters

The distance at which it leaves the zone: larger than the entry, so an entity on the edge does not flicker.

## Values

meters, at least sync_zoneEnterMeters, 2000 at most

## Example

```cfg
set sync_zoneExitMeters 180
```

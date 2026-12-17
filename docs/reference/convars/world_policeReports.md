---
name: world_policeReports
kind: convar
set_with: set (server only)
default: -1
read_by: macca-world
---

# world_policeReports

The police radio and the "crime reported" message: 1 as in the game, 0 off, -1 follows world_maxWantedLevel (off when it is 0).

## Values

-1, 0 or 1

## Example

```cfg
set world_policeReports -1
```

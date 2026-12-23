---
name: population_areaJoinMeters
kind: convar
set_with: set (server only)
default: 100
read_by: server
---

# population_areaJoinMeters

With population_mode shared: a player this close to a provider gets the population from it; two providers this close become one area (the one that was there keeps it).

## Values

meters, more than 0

## Example

```cfg
set population_areaJoinMeters 100
```

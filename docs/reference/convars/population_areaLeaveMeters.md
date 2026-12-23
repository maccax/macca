---
name: population_areaLeaveMeters
kind: convar
set_with: set (server only)
default: 160
read_by: server
---

# population_areaLeaveMeters

A player farther than this from their provider provides their own area, and keeps as theirs the population they saw near them. Larger than the join distance, so a player on the edge does not switch back and forth.

## Values

meters, at least population_areaJoinMeters, 2000 at most

## Example

```cfg
set population_areaLeaveMeters 160
```

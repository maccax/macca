---
name: population_areaDwellMs
kind: convar
set_with: set (server only)
default: 10000
read_by: server
---

# population_areaDwellMs

After a change of area, a player keeps it at least this long (unless they go farther than twice the leave distance): each change makes the population of their game appear again.

## Values

milliseconds, 600000 at most

## Example

```cfg
set population_areaDwellMs 10000
```

---
name: population_vehicleDensity
kind: convar
set_with: setr (also sent to every player)
default: 0.1
read_by: player
---

# population_vehicleDensity

The traffic, from 0 (none) to 1 (as in the game). Set by each player's engine after the game's own scripts; at 0, the cars left are removed too.

## Values

0 to 1

## Example

```cfg
setr population_vehicleDensity 0.1
```

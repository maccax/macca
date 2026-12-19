---
name: population_pedDensity
kind: convar
set_with: setr (also sent to every player)
default: 0.1
read_by: player
---

# population_pedDensity

The pedestrians and the people on the scenery (benches, counters), from 0 (none) to 1 (as in the game). Animals follow it: each player has their own, they are not shared. Set by each player's engine after the game's own scripts; at 0, those left are removed too. macca-world's population command and SetDensity export write it, in percent.

## Values

0 to 1

## Example

```cfg
setr population_pedDensity 0.1
```

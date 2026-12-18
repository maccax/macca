---
name: population_parkedVehicleDensity
kind: convar
set_with: setr (also sent to every player)
default: 0.1
read_by: player
---

# population_parkedVehicleDensity

The parked vehicles, from 0 (none) to 1 (as in the game). Set by each player's engine; at 0, those left are removed too.

## Values

0 to 1

## Example

```cfg
setr population_parkedVehicleDensity 0.1
```

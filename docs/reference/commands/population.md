---
name: population
kind: command
where: server console (macca-world)
permission: command.population
---

# population

Sets the population density, in percent (100 as in the game, 0 none): writes population_pedDensity, population_vehicleDensity and population_parkedVehicleDensity (parked cars follow vehicles) for every player.

```text
population <pedestrians %> [vehicles %]
```

## Example

```text
population 50 30
```

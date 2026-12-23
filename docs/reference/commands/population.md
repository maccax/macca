---
name: population
kind: command
where: server console, F8 (macca-world)
permission: command.population
---

# population

Sets the population density, in percent (100 as in the game, 0 none): writes population_pedDensity and population_vehicleDensity for every player. The parked cars are part of the scenery: they only change when the third number is given (population_parkedVehicleDensity).

```text
population <pedestrians %> [vehicles %] [parked %]
```

## Example

```text
population 50 30
```

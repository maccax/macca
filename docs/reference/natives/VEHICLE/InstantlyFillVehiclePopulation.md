---
name: InstantlyFillVehiclePopulation
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# InstantlyFillVehiclePopulation

Requests an immediate update of the vehicle population.

```lua
InstantlyFillVehiclePopulation(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
InstantlyFillVehiclePopulation()
```

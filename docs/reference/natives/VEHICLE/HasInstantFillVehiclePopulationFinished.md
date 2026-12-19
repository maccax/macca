---
name: HasInstantFillVehiclePopulationFinished
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# HasInstantFillVehiclePopulationFinished

Checks whether the immediate vehicle-population update has finished.

```lua
HasInstantFillVehiclePopulationFinished(): boolean
```

## Returns

true if the immediate vehicle-population update has finished, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasInstantFillVehiclePopulationFinished())
```

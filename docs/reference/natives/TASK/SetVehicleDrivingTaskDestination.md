---
name: SetVehicleDrivingTaskDestination
kind: native
category: TASK
status: stable
confidence: strong
---

# SetVehicleDrivingTaskDestination

Updates the destination vector for the vehicle's current driving task and marks that destination as active.

```lua
SetVehicleDrivingTaskDestination(vehicle: Vehicle, destination: vector3): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `destination` (vector3): Destination in world coordinates in x, y, z order.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- another destination for a car that is already on its way
local function changeDestination(car, place)
    SetVehicleDrivingTaskDestination(car, place)
end
```

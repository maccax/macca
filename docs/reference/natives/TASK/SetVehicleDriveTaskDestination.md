---
name: SetVehicleDriveTaskDestination
kind: native
category: TASK
status: stable
confidence: verified
---

# SetVehicleDriveTaskDestination

Changes the destination of the vehicle's current driving task.

```lua
SetVehicleDriveTaskDestination(vehicle: Vehicle, destination: vector3): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `destination` (vector3): New world destination.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- another destination for a car that is already on its way
local function changeDestination(car, place)
    SetVehicleDriveTaskDestination(car, place)
end
```

See also: SetDriveTaskCruiseSpeed

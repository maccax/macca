---
name: TaskVehicleAddNextDestination
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleAddNextDestination

Adds a destination to the current compatible driving task. The queue holds four pending destinations. Further additions are ignored while it is full.

```lua
TaskVehicleAddNextDestination(vehicle: Vehicle, destination: vector3): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- where this car goes next, once it has arrived
local function thenGoTo(car, place)
    TaskVehicleAddNextDestination(car, place)
end
```

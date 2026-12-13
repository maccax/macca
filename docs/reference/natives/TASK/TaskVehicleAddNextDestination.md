---
name: TaskVehicleAddNextDestination
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleAddNextDestination

Adds another destination to the current driving task.

```lua
TaskVehicleAddNextDestination(vehicle: Vehicle, destination: vector3): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.

## Returns

No return value.

## Notes

Client only.

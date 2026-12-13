---
name: Unnamed_14399
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_14399

Queues a vehicle-driving task towards a world destination with speed, driving flags and a distance parameter.

```lua
Unnamed_14399(driver: Entity, vehicle: Vehicle, destination: vector3, speed: number, drivingFlags: integer, distance: number): void
```

## Parameters

- `driver` (Entity): Current world entity handle.
- `vehicle` (Vehicle): Current vehicle handle.
- `destination` (vector3): Destination in world coordinates in x, y, z order.
- `speed` (number): Single-precision value. Units and limits are unresolved. Observed values: 3, 10.
- `drivingFlags` (integer): 32-bit integer. The valid domain is unresolved. Observed values: 0.
- `distance` (number): Single-precision value. Units and limits are unresolved. Observed values: 6, 5.

## Returns

No return value.

See also: ClearVehicleTasks, GetScriptTaskStatus

Nobody knows its real name yet: `Unnamed_14399` is a placeholder. An idea? Open an issue.

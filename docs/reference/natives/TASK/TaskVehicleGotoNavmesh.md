---
name: TaskVehicleGotoNavmesh
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleGotoNavmesh

Requests travel to a point. A zero or negative speed is replaced with 64. The stopping distance is passed separately.

```lua
TaskVehicleGotoNavmesh(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, drivingStyle: uint32, stopDistance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `stopDistance` (number): Distance from the destination at which to stop.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' goes to this place, off the roads
local function driveOffRoad(driver, car, place)
    TaskVehicleGotoNavmesh(driver, car, place, 10.0, 1065091, 5.0)
end
```

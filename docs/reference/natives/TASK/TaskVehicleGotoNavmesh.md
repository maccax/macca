---
name: TaskVehicleGotoNavmesh
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleGotoNavmesh

Directs the vehicle towards a point using navigation routing.

```lua
TaskVehicleGotoNavmesh(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, drivingStyle: uint32, stopDistance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `stopDistance` (number): Distance from the destination at which to stop.

## Returns

No return value.

## Notes

Client only.

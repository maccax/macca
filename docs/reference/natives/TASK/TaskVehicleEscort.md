---
name: TaskVehicleEscort
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskVehicleEscort

Makes the driver escort another vehicle.

```lua
TaskVehicleEscort(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, mode: integer, speed: number, drivingStyle: uint32, followDistance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed. Observed values include 3.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `followDistance` (number): Requested separation from the target. Observed values include -1.

## Returns

No return value.

## Notes

Client only. A following distance of −1 occurs. Use a separate lead vehicle and an assigned driver.

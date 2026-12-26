---
name: TaskVehicleDriveStraightToPoint
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleDriveStraightToPoint

Directs the driver to drive straight towards a point.

```lua
TaskVehicleDriveStraightToPoint(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, stopDistance: number, drivingStyle: uint32, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `stopDistance` (number): Distance from the destination at which to stop. Seen in the game: 0.1.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The second input is the vehicle. A position is supplied separately for the destination. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' goes straight to this place, without looking for a road
local function driveStraight(driver, car, place)
    TaskVehicleDriveStraightToPoint(driver, car, place, 10.0, 5.0, 1065091)
end
```

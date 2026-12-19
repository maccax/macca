---
name: TaskVehicleDriveToPoint2
kind: native
category: TASK
status: stable
confidence: probable
---

# TaskVehicleDriveToPoint2

The ped at the wheel drives the vehicle to a point.

```lua
TaskVehicleDriveToPoint2(vehicle: Vehicle, destination: vector3, speed: number, stopDistance: number, drivingStyle: uint32): void
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.
- `destination` (vector3): Where to go.
- `speed` (number): In metres per second (checked in game: 5 asked, 5 reached).
- `stopDistance` (number): How close to stop, in metres.
- `drivingStyle` (uint32): How to drive, as flags; few of them are understood.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026 in races. It needs a ped at the wheel. Beyond 200 m of the player the game puts the vehicle to sleep.

## Example

```lua
-- The ped at the wheel drives to a point at 20 m/s and stops within 1 m.
local function drive(vehicle, point)
    TaskVehicleDriveToPoint2(vehicle, point, 20.0, 1.0, 8388608)
end
```

See also: BringVehicleToHalt

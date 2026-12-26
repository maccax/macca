---
name: TaskVehiclePark
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehiclePark

Requests parking at the given position. Heading is in degrees. The second angle is in degrees. Its exact purpose is not confirmed yet.

```lua
TaskVehiclePark(ped: Ped, vehicle: Vehicle, position: vector3, heading: number, mode: integer, angleDegrees: number, keepEngineOn: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `position` (vector3): World position in x, y, z order.
- `heading` (number): Target heading in the game's angular convention, in degrees.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `angleDegrees` (number): An angle, in degrees; its exact use is still to be confirmed.
- `keepEngineOn` (boolean): Requests keeping the engine running. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a driver parks this car, turned towards the north
local function park(driver, car, place)
    TaskVehiclePark(driver, car, place, 0.0, 0, 20.0, false)
end
```

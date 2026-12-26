---
name: TaskVehicleDriveToTargetWithDirection
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveToTargetWithDirection

Configures a vehicle task with a target entity, a world position, driving options and a direction.

```lua
TaskVehicleDriveToTargetWithDirection(driver: Ped, vehicle: Vehicle, target: Entity, position: vector3, speed: number, drivingFlags: integer, mode: integer, optionA: boolean, optionB: boolean, direction: vector3): void
```

## Parameters

- `driver` (Ped): Current world entity handle.
- `vehicle` (Vehicle): Current vehicle handle.
- `target` (Entity): Target of the operation supplied as an entity handle.
- `position` (vector3): Position used by the operation in x, y, z order.
- `speed` (number): Single-precision value. Units and limits are not known yet.
- `drivingFlags` (integer): 32-bit integer. Which values are valid is not known yet.
- `mode` (integer): Selects the execution mode. The complete list is not known yet.
- `optionA` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `optionB` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `direction` (vector3): Three components in x, y, z order.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' joins 'target' at this place, and arrives towards the north
local function join(driver, car, target, place)
    TaskVehicleDriveToTargetWithDirection(driver, car, target, place, 15.0, 1065091, 0, true, true, vector3(0.0, 1.0, 0.0))
end
```

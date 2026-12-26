---
name: TaskVehicleFollow
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleFollow

Tells the driver to follow an entity in the vehicle.

```lua
TaskVehicleFollow(ped: Ped, vehicle: Vehicle, targetEntity: Entity, speed: number, drivingStyle: uint32, followDistance: integer, followOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `followDistance` (integer): Requested separation from the target.
- `followOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' follows the player, ten metres behind
local function followMe(driver, car)
    TaskVehicleFollow(driver, car, PlayerPedId(), 15.0, 1065091, 10)
end
```

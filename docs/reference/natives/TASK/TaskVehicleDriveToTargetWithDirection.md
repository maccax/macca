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
- `speed` (number): Single-precision value. Units and limits are unresolved.
- `drivingFlags` (integer): 32-bit integer. The valid domain is unresolved.
- `mode` (integer): Selects the execution mode. The complete enumeration is unresolved.
- `optionA` (boolean): Switch accepting false or true. Its individual effect is unresolved.
- `optionB` (boolean): Switch accepting false or true. Its individual effect is unresolved.
- `direction` (vector3): Three components in x, y, z order.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskVehicleDriveToTargetWithDirection(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 0, 0, true, true, GetEntityCoords(PlayerPedId()))
```

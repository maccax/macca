---
name: TaskVehiclePark
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehiclePark

Tells the driver to park at a position and heading.

```lua
TaskVehiclePark(ped: Ped, vehicle: Vehicle, position: vector3, heading: number, mode: integer, radius: number, keepEngineOn: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `position` (vector3): World position in x, y, z order.
- `heading` (number): Target heading in the game's angular convention, in radians.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `radius` (number): Radius of the relevant area in world distance units.
- `keepEngineOn` (boolean): Requests keeping the engine running. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskVehiclePark(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), GetEntityCoords(PlayerPedId()), 1.0, 0, 1.0, true)
```

---
name: TaskEveryoneLeaveVehicle
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskEveryoneLeaveVehicle

Tells all occupants to leave the vehicle.

```lua
TaskEveryoneLeaveVehicle(vehicle: Vehicle, exitOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `exitOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskEveryoneLeaveVehicle(GetVehiclePedIsUsing(PlayerPedId()), true)
```

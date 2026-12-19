---
name: ClearVehicleTasks
kind: native
category: TASK
status: stable
confidence: strong
---

# ClearVehicleTasks

Clears tasks assigned to the vehicle.

```lua
ClearVehicleTasks(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleTasks(GetVehiclePedIsUsing(PlayerPedId()))
```

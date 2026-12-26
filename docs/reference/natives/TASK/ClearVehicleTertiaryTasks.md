---
name: ClearVehicleTertiaryTasks
kind: native
category: TASK
status: stable
confidence: strong
---

# ClearVehicleTertiaryTasks

Clears tasks in the vehicle's third task group if that group has an active task.

```lua
ClearVehicleTertiaryTasks(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Available vehicle or null handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleTertiaryTasks(GetVehiclePedIsUsing(PlayerPedId()))
```

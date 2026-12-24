---
name: ClearVehicleTertiaryTasks
kind: native
category: TASK
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleTertiaryTasks(GetVehiclePedIsUsing(PlayerPedId()))
```

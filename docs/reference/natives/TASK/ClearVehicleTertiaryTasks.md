---
name: ClearVehicleTertiaryTasks
kind: native
category: TASK
status: experimental
confidence: strong
---

# ClearVehicleTertiaryTasks

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

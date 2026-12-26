---
name: IsVehicleDrivingToDestination
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsVehicleDrivingToDestination

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks for a drive to destination task on the vehicle.

```lua
IsVehicleDrivingToDestination(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks for a drive to destination task on the vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsVehicleDrivingToDestination(GetVehiclePedIsUsing(PlayerPedId())))
```

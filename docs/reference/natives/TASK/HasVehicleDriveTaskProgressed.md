---
name: HasVehicleDriveTaskProgressed
kind: native
category: TASK
status: experimental
confidence: strong
---

# HasVehicleDriveTaskProgressed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether driving has passed its initial stages. Arrival needs a separate check.

```lua
HasVehicleDriveTaskProgressed(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether driving has passed its initial stages. Arrival needs a separate check.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasVehicleDriveTaskProgressed(GetVehiclePedIsUsing(PlayerPedId())))
```

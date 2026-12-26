---
name: IsVehicleABoat
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleABoat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the vehicle is treated as a boat.

```lua
IsVehicleABoat(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the vehicle is treated as a boat.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsVehicleABoat(GetVehiclePedIsUsing(PlayerPedId())))
```

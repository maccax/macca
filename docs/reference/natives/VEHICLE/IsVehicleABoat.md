---
name: IsVehicleABoat
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleABoat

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

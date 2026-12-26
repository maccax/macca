---
name: IsVehicleABoat
kind: native
category: VEHICLE
status: stable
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

True if the vehicle is treated as a boat.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleABoat(GetVehiclePedIsUsing(PlayerPedId())))
```

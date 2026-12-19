---
name: IsVehicleInBurnout
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleInBurnout

Checks whether the vehicle is performing a burnout.

```lua
IsVehicleInBurnout(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle is performing a burnout, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleInBurnout(GetVehiclePedIsUsing(PlayerPedId())))
```

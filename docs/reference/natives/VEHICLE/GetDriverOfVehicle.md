---
name: GetDriverOfVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetDriverOfVehicle

Returns the ped in the driver's seat, or 0 when there is no driver.

```lua
GetDriverOfVehicle(vehicle: Vehicle): Ped
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The ped in the driver's seat, or 0 when there is no driver.

## Notes

Client only. An empty driver's seat gives 0. Compare with the driver's seat query when identifying a particular ped. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDriverOfVehicle(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: GetPedInVehicleSeat, IsVehicleSeatFree

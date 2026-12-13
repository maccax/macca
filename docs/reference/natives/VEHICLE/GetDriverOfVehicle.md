---
name: GetDriverOfVehicle
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetDriverOfVehicle

Returns the ped in the driver’s seat, or 0 when there is no driver.

```lua
GetDriverOfVehicle(vehicle: Vehicle): Ped
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The ped in the driver’s seat, or 0 when there is no driver.

## Notes

Client only. An empty driver’s seat gives 0. Compare with the driver’s seat query when identifying a particular ped.

See also: GetPedInVehicleSeat, IsVehicleSeatFree

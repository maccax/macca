---
name: IsVehicleStopped
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsVehicleStopped

Checks whether the vehicle is stopped.

```lua
IsVehicleStopped(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle is stopped, otherwise false.

## Notes

Client only.

See also: SetVehicleHandbrake, IsVehicleBroughtToHalt

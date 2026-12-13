---
name: IsVehicleBroughtToHalt
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleBroughtToHalt

Checks whether the vehicle has reached a halt under a halt request.

```lua
IsVehicleBroughtToHalt(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle has reached a halt under a halt request, otherwise false.

## Notes

Client only.

See also: IsVehicleStopped, SetVehicleHandbrake

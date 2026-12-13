---
name: SetVehicleDoorControl
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleDoorControl

Controls movement of a vehicle door towards an opening angle.

```lua
SetVehicleDoorControl(vehicle: Vehicle, doorIndex: integer, speedSetting: integer, doorAngle: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `speedSetting` (integer): Integer controlling the door’s movement rate. The scale is unconfirmed.
- `doorAngle` (number): Target opening of the door. The conversion to a physical angle is unconfirmed.

## Returns

No return value.

## Notes

Client only.

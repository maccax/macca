---
name: SetVehicleDoorBroken
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleDoorBroken

Marks one vehicle door as broken.

```lua
SetVehicleDoorBroken(vehicle: Vehicle, doorIndex: integer, detach: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `detach` (boolean): Requests removal of the broken door. Accepts true or false.

## Returns

No return value.

## Notes

Client only.

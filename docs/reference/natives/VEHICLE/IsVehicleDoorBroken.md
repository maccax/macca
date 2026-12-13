---
name: IsVehicleDoorBroken
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleDoorBroken

Checks whether a particular vehicle door is broken.

```lua
IsVehicleDoorBroken(vehicle: Vehicle, doorIndex: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle. Observed values include 1, 3, 2, 0, 5.

## Returns

true if a particular vehicle door is broken, otherwise false.

## Notes

Client only.

---
name: IsVehicleWindowIntact
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleWindowIntact

Checks whether the selected vehicle window is intact.

```lua
IsVehicleWindowIntact(vehicle: Vehicle, windowIndex: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `windowIndex` (integer): Index of a window fitted to the vehicle.

## Returns

true if the selected vehicle window is intact, otherwise false.

## Notes

Client only.

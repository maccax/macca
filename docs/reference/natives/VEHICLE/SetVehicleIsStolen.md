---
name: SetVehicleIsStolen
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleIsStolen

Sets the vehicle's stolen flag.

```lua
SetVehicleIsStolen(vehicle: Vehicle, stolen: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `stolen` (boolean): Marks the vehicle as stolen. Accepts true or false.

## Returns

No return value.

## Notes

Client only.

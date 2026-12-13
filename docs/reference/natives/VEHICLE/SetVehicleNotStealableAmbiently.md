---
name: SetVehicleNotStealableAmbiently
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleNotStealableAmbiently

Controls whether ambient characters can steal this vehicle.

```lua
SetVehicleNotStealableAmbiently(vehicle: Vehicle, disabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `disabled` (boolean): Suppresses the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only.

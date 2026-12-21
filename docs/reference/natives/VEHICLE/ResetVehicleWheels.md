---
name: ResetVehicleWheels
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# ResetVehicleWheels

Resets the vehicle wheels and updates related parts.

```lua
ResetVehicleWheels(vehicle: Vehicle, toggle: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `toggle` (boolean): True forces the active variant. False lets some models choose.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetVehicleWheels(vehicle, toggle)
```

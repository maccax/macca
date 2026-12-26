---
name: ResetVehicleWheels
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# ResetVehicleWheels

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

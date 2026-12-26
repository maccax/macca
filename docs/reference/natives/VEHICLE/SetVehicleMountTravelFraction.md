---
name: SetVehicleMountTravelFraction
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetVehicleMountTravelFraction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets travel on the first mount joint when physics conditions allow.

```lua
SetVehicleMountTravelFraction(vehicle: Vehicle, fraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `fraction` (number): Travel fraction from 0 to 1 inclusive.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehicleMountTravelFraction(vehicle, fraction)
```

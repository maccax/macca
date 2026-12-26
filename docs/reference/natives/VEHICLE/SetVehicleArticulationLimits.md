---
name: SetVehicleArticulationLimits
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetVehicleArticulationLimits

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets joint limits on matching vehicle mechanisms.

```lua
SetVehicleArticulationLimits(vehicle: Vehicle, axisIndex: integer, firstLimit: number, secondLimit: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `axisIndex` (integer): Select 0, 1 or 2.
- `firstLimit` (number): First stop within the model limits.
- `secondLimit` (number): Second stop within the model limits.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehicleArticulationLimits(vehicle, axisIndex, firstLimit, secondLimit)
```

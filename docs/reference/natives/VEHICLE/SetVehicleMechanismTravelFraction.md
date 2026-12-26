---
name: SetVehicleMechanismTravelFraction
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetVehicleMechanismTravelFraction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Positions the first matching mechanism at a fraction of its travel.

```lua
SetVehicleMechanismTravelFraction(vehicle: Vehicle, fraction: number): void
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
SetVehicleMechanismTravelFraction(vehicle, fraction)
```

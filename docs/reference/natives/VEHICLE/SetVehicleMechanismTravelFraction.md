---
name: SetVehicleMechanismTravelFraction
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleMechanismTravelFraction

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleMechanismTravelFraction(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

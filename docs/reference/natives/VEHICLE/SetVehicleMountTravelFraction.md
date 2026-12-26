---
name: SetVehicleMountTravelFraction
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleMountTravelFraction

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleMountTravelFraction(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

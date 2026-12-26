---
name: SetMinimumPetrolLevelFraction
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetMinimumPetrolLevelFraction

Stores a minimum fraction for each tank and raises lower levels to it. Higher levels stay unchanged.

```lua
SetMinimumPetrolLevelFraction(vehicle: Vehicle, fuelFraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `fuelFraction` (number): Fraction of each tank's capacity, clamped to the range from 0 to 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimumPetrolLevelFraction(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

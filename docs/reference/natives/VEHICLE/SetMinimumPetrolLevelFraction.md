---
name: SetMinimumPetrolLevelFraction
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetMinimumPetrolLevelFraction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetMinimumPetrolLevelFraction(vehicle, fuelFraction)
```

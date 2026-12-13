---
name: SetPetrolLevelFraction
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetPetrolLevelFraction

Sets the fuel quantity as a fraction of tank capacity. Values outside 0 to 1 are ignored.

```lua
SetPetrolLevelFraction(vehicle: Vehicle, fuelFraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `fuelFraction` (number): Unitless fraction, 0.0 empty to 1.0 full. Examples: 1.0, 0.1, 0, 0.75.

## Returns

No return value.

## Notes

Client only.

See also: GetPetrolCapacityAndLevel

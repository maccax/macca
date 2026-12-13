---
name: GetPetrolCapacityAndLevel
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# GetPetrolCapacityAndLevel

Writes the tank capacity and current fuel quantity to two separate outputs. Their ratio is the fill fraction.

```lua
GetPetrolCapacityAndLevel(vehicle: Vehicle, capacityOut: float output, levelOut: float output): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `capacityOut` (float output): Writable destination for the total tank capacity. Written only for a vehicle with a fuel component. Absolute volume unit unconfirmed.
- `levelOut` (float output): Writable destination for the current amount of fuel, in the same unit as capacityOut.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: SetPetrolLevelFraction

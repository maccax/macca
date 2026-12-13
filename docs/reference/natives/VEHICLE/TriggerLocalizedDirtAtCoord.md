---
name: TriggerLocalizedDirtAtCoord
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# TriggerLocalizedDirtAtCoord

Applies localized dirt to a vehicle at the supplied position in world or vehicle coordinates.

```lua
TriggerLocalizedDirtAtCoord(vehicle: Vehicle, effectPosition: vector3, dirtAmount: number, worldSpace: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `effectPosition` (vector3): Dirt application point in x, y, z order, in world units. The worldSpace flag selects the coordinate system.
- `dirtAmount` (number): Magnitude of the localized dirt effect. A value of 10 is attested. Units and bounds are unknown.
- `worldSpace` (boolean): True converts a world position into vehicle coordinates. False takes the position relative to the vehicle.

## Returns

No return value.

## Notes

Client only.

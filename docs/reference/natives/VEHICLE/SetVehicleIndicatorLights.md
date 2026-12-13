---
name: SetVehicleIndicatorLights
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleIndicatorLights

Changes one of a vehicle's two turn indicators.

```lua
SetVehicleIndicatorLights(vehicle: Vehicle, side: boolean, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `side` (boolean): Side selector. False and true address the two indicators separately. Their left/right order is unconfirmed.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only.

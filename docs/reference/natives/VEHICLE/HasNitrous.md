---
name: HasNitrous
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# HasNitrous

Tests whether a vehicle has nitrous equipment fitted.

```lua
HasNitrous(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.

## Returns

True if the vehicle has nitrous fitted.

## Notes

Client only.

See also: SetVehicleMod, SetNitrousLevel

---
name: GetVehiclePartGroupDamage
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehiclePartGroupDamage

Returns damage for the named vehicle part group. A missing vehicle or component yields zero. For the engine group this is the complement of engine health.

```lua
GetVehiclePartGroupDamage(vehicle: Vehicle, partGroupHash: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `partGroupHash` (Hash): 32-bit name hash. Observed: Windows (0xBF7DCC43), 1970334199.

## Returns

Single-precision number. Its unit is unconfirmed.

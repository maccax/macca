---
name: GetVehiclePropSet
kind: native
category: PROPSET
status: experimental
confidence: strong
---

# GetVehiclePropSet

Returns the prop-set reference in the selected vehicle slot, or 0 if empty.

```lua
GetVehiclePropSet(vehicle: Vehicle, propSetSlot: integer): PropSet
```

## Parameters

- `vehicle` (Vehicle): Handle of the vehicle that owns the prop-set slots.
- `propSetSlot` (integer): Vehicle prop-set slot from 0 through 7. Supply a nonnegative index.

## Returns

The prop-set reference in the selected vehicle slot, or 0 if empty.

## Notes

Client only.

See also: AddPropSetForVehicle, DeletePropSet

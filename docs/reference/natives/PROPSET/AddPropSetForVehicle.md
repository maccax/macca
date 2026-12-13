---
name: AddPropSetForVehicle
kind: native
category: PROPSET
status: experimental
confidence: probable
---

# AddPropSetForVehicle

Requests a prop-set definition for this vehicle.

```lua
AddPropSetForVehicle(vehicle: Vehicle, propSetKey: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the vehicle that owns the prop-set slots.
- `propSetKey` (Hash): 32-bit identifier of a prop-set definition.

## Returns

No return value.

## Notes

Experimental client call.

See also: DeletePropSet, GetVehiclePropSet

---
name: AddPropSetForVehicle
kind: native
category: PROPSET
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPropSetForVehicle(GetVehiclePedIsUsing(PlayerPedId()), propSetKey)
```

See also: DeletePropSet, GetVehiclePropSet

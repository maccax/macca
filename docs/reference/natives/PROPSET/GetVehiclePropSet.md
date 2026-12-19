---
name: GetVehiclePropSet
kind: native
category: PROPSET
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehiclePropSet(GetVehiclePedIsUsing(PlayerPedId()), 0))
```

See also: AddPropSetForVehicle, DeletePropSet

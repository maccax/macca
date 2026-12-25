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

Client only. Seen in game on 24 and 25/12/2026: a load takes one to three slots, from 0 to 7. Most are in slot 1; the things of a glove box or a dashboard, in slot 2. Those of a boot or of the box of a lorry gave 0 everywhere, though the things were there.

## Example

```lua
print(GetVehiclePropSet(GetVehiclePedIsUsing(PlayerPedId()), 0))
```

See also: AddPropSetForVehicle, DeletePropSet

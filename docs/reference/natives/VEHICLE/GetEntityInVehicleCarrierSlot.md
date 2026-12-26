---
name: GetEntityInVehicleCarrierSlot
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetEntityInVehicleCarrierSlot

Returns the entity in a vehicle carrier slot or a null handle.

```lua
GetEntityInVehicleCarrierSlot(vehicle: Vehicle, slotIndex: integer): Entity
```

## Parameters

- `vehicle` (Vehicle): Vehicle in the world.
- `slotIndex` (integer): Zero-based carrier slot.

## Returns

The entity in the vehicle's carrier slot, or a null handle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityInVehicleCarrierSlot(GetVehiclePedIsUsing(PlayerPedId()), 0))
```

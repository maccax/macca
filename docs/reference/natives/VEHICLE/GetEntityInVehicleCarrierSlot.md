---
name: GetEntityInVehicleCarrierSlot
kind: native
category: VEHICLE
status: experimental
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

Returns the entity in a vehicle carrier slot or a null handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- slotIndex: zero-based carrier slot
print(GetEntityInVehicleCarrierSlot(GetVehiclePedIsUsing(PlayerPedId()), slotIndex))
```

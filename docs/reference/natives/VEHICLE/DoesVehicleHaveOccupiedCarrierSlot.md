---
name: DoesVehicleHaveOccupiedCarrierSlot
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DoesVehicleHaveOccupiedCarrierSlot

Checks whether any vehicle carrier slot is occupied.

```lua
DoesVehicleHaveOccupiedCarrierSlot(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether any vehicle carrier slot is occupied.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(DoesVehicleHaveOccupiedCarrierSlot(GetVehiclePedIsUsing(PlayerPedId())))
```

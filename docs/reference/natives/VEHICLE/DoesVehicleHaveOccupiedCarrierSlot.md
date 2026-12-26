---
name: DoesVehicleHaveOccupiedCarrierSlot
kind: native
category: VEHICLE
status: stable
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

True if at least one of the vehicle's carrier slots is occupied.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesVehicleHaveOccupiedCarrierSlot(GetVehiclePedIsUsing(PlayerPedId())))
```

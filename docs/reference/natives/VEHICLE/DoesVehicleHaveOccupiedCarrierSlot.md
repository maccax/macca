---
name: DoesVehicleHaveOccupiedCarrierSlot
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DoesVehicleHaveOccupiedCarrierSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

---
name: EnsureVehicleInventory
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# EnsureVehicleInventory

Tries to add an inventory component to the vehicle if needed. Reports whether it is present afterwards.

```lua
EnsureVehicleInventory(vehicleLive: Vehicle): boolean
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Tries to add an inventory component to the vehicle if needed. Reports whether it is present afterwards.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(EnsureVehicleInventory(GetVehiclePedIsUsing(PlayerPedId())))
```

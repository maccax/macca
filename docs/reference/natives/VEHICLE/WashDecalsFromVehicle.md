---
name: WashDecalsFromVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# WashDecalsFromVehicle

Reduces washable decals on the vehicle by the given amount, down to zero.

```lua
WashDecalsFromVehicle(vehicle: Vehicle, amount: number): void
```

## Parameters

- `vehicle` (Vehicle): Existing vehicle.
- `amount` (number): Amount to subtract per pass, 0.05 observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WashDecalsFromVehicle(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

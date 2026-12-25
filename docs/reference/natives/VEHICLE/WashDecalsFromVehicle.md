---
name: WashDecalsFromVehicle
kind: native
category: VEHICLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
WashDecalsFromVehicle(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

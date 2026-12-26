---
name: ResetVehicleWheels
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ResetVehicleWheels

Resets the vehicle wheels and updates related parts.

```lua
ResetVehicleWheels(vehicle: Vehicle, toggle: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `toggle` (boolean): True forces the active variant. False lets some models choose.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetVehicleWheels(GetVehiclePedIsUsing(PlayerPedId()), true)
```

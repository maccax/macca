---
name: SetVehicleGravity
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleGravity

Enables or disables gravity on the vehicle.

```lua
SetVehicleGravity(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `enabled` (boolean): True enables it. False disables it.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: without gravity, a car pushed upwards keeps rising; given back, it falls.

## Example

```lua
SetVehicleGravity(GetVehiclePedIsUsing(PlayerPedId()), true)
```

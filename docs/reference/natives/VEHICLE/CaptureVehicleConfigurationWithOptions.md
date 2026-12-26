---
name: CaptureVehicleConfigurationWithOptions
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# CaptureVehicleConfigurationWithOptions

Saves the vehicle configuration and returns its ID or zero on failure.

```lua
CaptureVehicleConfigurationWithOptions(vehicle: Vehicle, full: boolean): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose configuration should be saved.
- `full` (boolean): Include additional data if capacity permits.

## Returns

The saved vehicle configuration ID, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CaptureVehicleConfigurationWithOptions(GetVehiclePedIsUsing(PlayerPedId()), true))
```

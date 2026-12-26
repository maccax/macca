---
name: CaptureVehicleConfigurationWithOptions
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# CaptureVehicleConfigurationWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Saves the vehicle configuration and returns its ID or zero on failure.

```lua
CaptureVehicleConfigurationWithOptions(vehicle: Vehicle, full: boolean): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose configuration should be saved.
- `full` (boolean): Include additional data if capacity permits.

## Returns

Saves the vehicle configuration and returns its ID or zero on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(CaptureVehicleConfigurationWithOptions(GetVehiclePedIsUsing(PlayerPedId()), true))
```

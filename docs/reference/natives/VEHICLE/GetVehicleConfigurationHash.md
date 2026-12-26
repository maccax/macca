---
name: GetVehicleConfigurationHash
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehicleConfigurationHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Computes a vehicle configuration key, or zero on failure.

```lua
GetVehicleConfigurationHash(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Computes a vehicle configuration key, or zero on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetVehicleConfigurationHash(GetVehiclePedIsUsing(PlayerPedId())))
```

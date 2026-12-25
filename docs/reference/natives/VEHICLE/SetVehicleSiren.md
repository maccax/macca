---
name: SetVehicleSiren
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleSiren

Turns the vehicle siren on or off.

```lua
SetVehicleSiren(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `enabled` (boolean): True to enable the setting, false to disable it.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehicleSiren(GetVehiclePedIsUsing(PlayerPedId()), true)
```

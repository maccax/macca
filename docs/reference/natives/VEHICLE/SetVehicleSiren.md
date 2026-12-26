---
name: SetVehicleSiren
kind: native
category: VEHICLE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleSiren(GetVehiclePedIsUsing(PlayerPedId()), true)
```

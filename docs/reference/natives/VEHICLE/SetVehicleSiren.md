---
name: SetVehicleSiren
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleSiren

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

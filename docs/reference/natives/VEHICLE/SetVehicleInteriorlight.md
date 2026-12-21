---
name: SetVehicleInteriorlight
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleInteriorlight

Switches the light inside the vehicle on or off.

```lua
SetVehicleInteriorlight(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `enabled` (boolean): True enables it. False disables it.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the light inside the car comes on.

## Example

```lua
SetVehicleInteriorlight(GetVehiclePedIsUsing(PlayerPedId()), true)
```

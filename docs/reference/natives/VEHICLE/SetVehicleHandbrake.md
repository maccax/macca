---
name: SetVehicleHandbrake
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleHandbrake

Applies or releases the vehicle's handbrake.

```lua
SetVehicleHandbrake(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only. Does nothing on a parked car nobody uses: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleHandbrake(vehicle, true) end
```

See also: IsVehicleBroughtToHalt, IsVehicleStopped

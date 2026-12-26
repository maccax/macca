---
name: SetVehicleDirtLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleDirtLevel

Sets the amount of dirt on the vehicle.

```lua
SetVehicleDirtLevel(vehicle: Vehicle, dirtLevel: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `dirtLevel` (number): Dirt fraction, 0.0 clean through 1.0 dirty. Values are clamped.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Use the 0-1 scale. ResetAllVehicleDirt removes accumulated dirt. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetVehicleDirtLevel(car, 0.25) end
```

See also: ResetAllVehicleDirt, SetVehicleFixed

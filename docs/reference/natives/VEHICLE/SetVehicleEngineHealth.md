---
name: SetVehicleEngineHealth
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleEngineHealth

Sets engine condition as a fraction of full health.

```lua
SetVehicleEngineHealth(vehicle: Vehicle, engineHealth: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose engine parts should be updated.
- `engineHealth` (number): Relative engine health. Use 1 for undamaged and 0 for full damage on the normal scale. Stay between 0 and 1.

## Returns

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleEngineHealth(vehicle, 1.0) end
```

See also: SetVehicleBodyHealth, GetVehicleEngineHealth

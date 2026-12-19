---
name: SetVehicleForwardSpeed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleForwardSpeed

Sets speed along the vehicle's forward axis. Zero stops it.

```lua
SetVehicleForwardSpeed(vehicle: Vehicle, speed: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `speed` (number): Forward speed in metres per second. 0 stops the vehicle.

## Returns

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleForwardSpeed(vehicle, 5.0) end
```

See also: ApplyForceToEntityCenterOfMass, GetEntitySpeed

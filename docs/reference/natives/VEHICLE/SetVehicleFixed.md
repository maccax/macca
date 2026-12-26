---
name: SetVehicleFixed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleFixed

Repairs the vehicle's engine and bodywork.

```lua
SetVehicleFixed(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleFixed(vehicle) end
```

See also: GetVehicleEngineHealth, SetVehicleBodyHealth, SetVehicleCanBeVisiblyDamaged, SetVehicleIsConsideredByPlayer

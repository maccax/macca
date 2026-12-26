---
name: SetVehicleOnGroundProperly
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleOnGroundProperly

Attempts to settle the vehicle on its wheels on the ground.

```lua
SetVehicleOnGroundProperly(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

true if the vehicle was placed on the ground, otherwise false. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(SetVehicleOnGroundProperly(vehicle)) end
```

See also: SetEntityRotation, GetEntityRotation

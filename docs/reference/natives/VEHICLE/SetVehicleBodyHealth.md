---
name: SetVehicleBodyHealth
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleBodyHealth

Sets bodywork condition as a fraction of full health.

```lua
SetVehicleBodyHealth(vehicle: Vehicle, bodyHealth: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose body condition should change.
- `bodyHealth` (number): Relative body health. Use 1 to request an undamaged body. The reading can differ from the requested value.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Seen in game on 20/12/2026: from 0 to 1; the reading is close, not the same: 0.5 gave 0.59, 0 gave 0.11.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleBodyHealth(vehicle, 1.0) end
```

See also: SetVehicleFixed, SetVehicleEngineHealth

---
name: SetVehicleEngineOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleEngineOn

Starts or stops the engine and controls automatic restart.

```lua
SetVehicleEngineOn(vehicle: Vehicle, on: boolean, instantly: boolean, disableAutoStart: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `on` (boolean): true starts the engine, false stops it.
- `instantly` (boolean): true requests an immediate change, false allows the normal transition.
- `disableAutoStart` (boolean): true prevents automatic restart.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetVehicleEngineOn(car, false, true, true) end
```

See also: SetVehicleEngineCanDegrade, GetIsVehicleEngineRunning

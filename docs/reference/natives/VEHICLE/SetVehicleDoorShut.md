---
name: SetVehicleDoorShut
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorShut

Closes one vehicle door.

```lua
SetVehicleDoorShut(vehicle: Vehicle, doorIndex: integer, instantly: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `doorIndex` (integer): Door fitted on this model. Index 0 is the front left door. Indices 0-5 are commonly used.
- `instantly` (boolean): true requests an immediate change, false allows the normal transition.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleDoorShut(vehicle, 0, false) end
```

See also: SetVehicleDoorsShut, SetVehicleDoorOpen

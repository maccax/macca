---
name: SetVehicleDoorOpen
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorOpen

Opens one of the vehicle's doors.

```lua
SetVehicleDoorOpen(vehicle: Vehicle, doorIndex: integer, loose: boolean, instantly: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `doorIndex` (integer): The door, by its number: [numbers.md](../../numbers.md) has them all. 0 is the front left one; a car has 0 to 5, the bonnet and the boot included.
- `loose` (boolean): Loose-door option. false is used for normal opening. The effect of true is not confirmed yet.
- `instantly` (boolean): true requests an immediate change, false allows the normal transition.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetVehicleDoorOpen(car, 0, false, false) end
```

See also: SetVehicleDoorShut, GetVehicleDoorAngleRatio

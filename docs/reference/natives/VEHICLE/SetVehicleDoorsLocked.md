---
name: SetVehicleDoorsLocked
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorsLocked

Changes the lock state of the vehicle's doors.

```lua
SetVehicleDoorsLocked(vehicle: Vehicle, lockStatus: integer): void
```

## Parameters

- `vehicle` (Vehicle): Use an existing vehicle with a door component.
- `lockStatus` (integer): The lock code, 0 to 20 (others are ignored). 1 unlocks; 2 locks from the outside; 4 also keeps people from getting out; 3 treats the player and the other characters differently; 5 and 7 can be replaced by the game; 8 and 10 partly behave like 2; 11 follows the lock of each door; 20 adds a check of its own for the character. What the others mean is still unknown.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. State 4 was seen in game on 19/12/2026: the driver cannot get out; with state 2 they can. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleDoorsLocked(vehicle, 1) end
```

See also: GetVehicleDoorAngleRatio, GetVehicleDoorLockStatus

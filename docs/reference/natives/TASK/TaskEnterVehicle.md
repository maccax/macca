---
name: TaskEnterVehicle
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskEnterVehicle

Tells the ped to enter the vehicle at the requested seat.

```lua
TaskEnterVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: integer, seatIndex: integer, moveBlendRatio: number, enterFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds. Seen in the game: -1, 20000.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait. Seen in the game: 1.5.
- `enterFlags` (uint32): How to get in: add the numbers of [numbers.md](../../numbers.md) together. 1 resumes an interrupted entry. 4 pulls the occupant out whatever their relationship to the ped (seen in game: without it, the ped waits at the door).

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Seen in game on 18/12/2026: the player walks to the door and sits at the seat asked (0, the first passenger), beside another player at the wheel. Flags 1 | 4 pull out an occupant (seen on the test bench); 0x4000 pulls no one out. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- Into the nearest car, first passenger seat.
local me = PlayerPedId()
local p = GetEntityCoords(me)
local car = GetClosestVehicle(p, 8.0, 0, 70)
if car ~= 0 then
    TaskEnterVehicle(me, car, 10000, 0, 1.0, 1)
end
```

See also: GetPedInVehicleSeat, GetScriptTaskStatus

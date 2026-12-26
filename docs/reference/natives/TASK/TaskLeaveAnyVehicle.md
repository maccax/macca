---
name: TaskLeaveAnyVehicle
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskLeaveAnyVehicle

Tells the ped to leave its current vehicle.

```lua
TaskLeaveAnyVehicle(ped: Ped, delayMs: integer, exitFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `delayMs` (integer): Delay associated with the exit request, in milliseconds. Seen in the game: 0.
- `exitFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 80, 1, 528, 8257, 33024, 67108929.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Seen in game on 18/12/2026: 0, 0 makes the ped open the door and get out normally. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
TaskLeaveAnyVehicle(PlayerPedId(), 0, 0)
```

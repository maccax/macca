---
name: TaskTurnPedToFaceCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskTurnPedToFaceCoord

Turns the ped to face a world position.

```lua
TaskTurnPedToFaceCoord(ped: Ped, position: vector3, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Seen in the game: 0, 3000.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
TaskTurnPedToFaceCoord(PlayerPedId(), GetEntityCoords(PlayerPedId()), 0)
```

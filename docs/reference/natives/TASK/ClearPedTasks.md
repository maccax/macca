---
name: ClearPedTasks
kind: native
category: TASK
status: stable
confidence: strong
---

# ClearPedTasks

Cancels the ped's current tasks.

```lua
ClearPedTasks(ped: Ped, clearOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `clearOption` (boolean): Enables an additional cancellation path. The subset of behaviours affected is not confirmed yet. Accepts true or false.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The extra trailing zero sometimes supplied by callers is ignored. With the switch set, one additional cancellation path runs for states other than 3. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
ClearPedTasks(PlayerPedId(), true)
```

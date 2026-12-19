---
name: ClearPedSecondaryTask
kind: native
category: TASK
status: stable
confidence: verified
---

# ClearPedSecondaryTask

Clears the ped's secondary task.

```lua
ClearPedSecondaryTask(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

No return value.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
ClearPedSecondaryTask(PlayerPedId())
```
